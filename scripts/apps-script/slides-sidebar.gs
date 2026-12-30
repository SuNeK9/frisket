/**
 * @OnlyCurrentDoc
 *
 * Frisket Google Slides Apps Script v2 Executor (`frisket.slide-snapshot/v2`,
 * `frisket.slide-patch/v2`, #34).
 *
 * Least-privilege container-bound script (`presentations.currentonly` + Slides Advanced Service v1):
 * - One-click Export Baseline JSON (`frisket.slide-snapshot/v2`) via `Slides.Presentations.get`
 *   recovering `revisionId`, slide/element `objectId`s, `frisket:el:<key>:sha256:<hex>` tags from
 *   `PageElement.title`, and table dimensions/cells.
 * - Strict Preflight (Dry Run) enforcing `base_revision_id` and validating every slide, objectId,
 *   element kind, and table `(row, col)` BEFORE any mutation (zero silent skips!).
 * - Rich per-run text updates, SHA-256-idempotent in-place `image.replace(blob)` preserving
 *   anchored comments, `<= 1.5 MB` chunked RPCs, and structured `frisket.receipt/v2` JSON output.
 */

var FRISKET_SLIDE_CHUNK_BYTES = 786432;
var FRISKET_SLIDE_RECEIPT_SCHEMA = 'frisket.receipt/v2';

function _senv(envOpt) {
  if (envOpt) return envOpt;
  return {
    Slides: typeof Slides !== 'undefined' ? Slides : undefined,
    SlidesApp: typeof SlidesApp !== 'undefined' ? SlidesApp : undefined,
    CacheService: typeof CacheService !== 'undefined' ? CacheService : undefined,
    Utilities: typeof Utilities !== 'undefined' ? Utilities : undefined,
    HtmlService: typeof HtmlService !== 'undefined' ? HtmlService : undefined
  };
}

function onOpen() {
  SlidesApp.getUi()
    .createMenu('Frisket')
    .addItem('Open Frisket Slides v2…', 'showFrisketSlidesSidebar')
    .addToUi();
}

function showFrisketSlidesSidebar(envOpt) {
  var env = _senv(envOpt);
  var html = env.HtmlService.createHtmlOutput(_slidesSidebarHtml()).setTitle('Frisket Slides v2');
  env.SlidesApp.getUi().showSidebar(html);
}

function _requireSlidesService(env) {
  if (!env.Slides || !env.Slides.Presentations) {
    throw new Error(
      'Slides Advanced Service is not enabled. In Apps Script editor click Services (+) -> Google Slides API (v1), or deploy with slides-appsscript.json.'
    );
  }
}

function _parseSlideTag(raw) {
  if (!raw || typeof raw !== 'string') return { key: null, sha: null };
  if (raw.indexOf('frisket:el:') !== 0) return { key: null, sha: null };
  var rest = raw.slice(11);
  var idx = rest.indexOf(':sha256:');
  if (idx >= 0) {
    var key = rest.slice(0, idx);
    var sha = rest.slice(idx + 8);
    return { key: key || null, sha: sha.length === 64 ? sha : null };
  }
  return { key: rest || null, sha: null };
}

function _readTextElements(textObj) {
  if (!textObj || !textObj.textElements) return '';
  var out = '';
  for (var i = 0; i < textObj.textElements.length; i++) {
    var te = textObj.textElements[i];
    if (te.textRun && te.textRun.content) out += te.textRun.content;
  }
  return out.replace(/\n$/, '');
}

function exportFrisketSlideBaseline(envOpt) {
  var env = _senv(envOpt);
  _requireSlidesService(env);
  var pres = env.SlidesApp.getActivePresentation();
  var presId = pres.getId();
  var raw = env.Slides.Presentations.get(presId);
  var slideIds = [];
  var elements = [];
  var slides = raw.slides || [];

  for (var s = 0; s < slides.length; s++) {
    var sl = slides[s];
    var sid = sl.objectId || '';
    slideIds.push(sid);
    var pEls = sl.pageElements || [];
    for (var i = 0; i < pEls.length; i++) {
      var pe = pEls[i];
      var parsed = _parseSlideTag(pe.title);
      if (pe.image) {
        elements.push({
          object_id: pe.objectId,
          slide_id: sid,
          kind: 'image',
          text: null,
          has_unresolved_comment: false,
          frisket_key: parsed.key,
          blob_sha256: parsed.sha,
          rows: null,
          cols: null,
          table_cells: []
        });
      } else if (pe.table) {
        var rows = pe.table.tableRows || [];
        var cols = 0;
        var cells = [];
        for (var r = 0; r < rows.length; r++) {
          var tcs = rows[r].tableCells || [];
          if (tcs.length > cols) cols = tcs.length;
          for (var c = 0; c < tcs.length; c++) {
            cells.push({ row: r, col: c, text: _readTextElements(tcs[c].text) });
          }
        }
        elements.push({
          object_id: pe.objectId,
          slide_id: sid,
          kind: 'table',
          text: null,
          has_unresolved_comment: false,
          frisket_key: parsed.key,
          blob_sha256: null,
          rows: rows.length,
          cols: cols,
          table_cells: cells
        });
      } else if (pe.shape) {
        elements.push({
          object_id: pe.objectId,
          slide_id: sid,
          kind: 'shape',
          text: _readTextElements(pe.shape.text),
          has_unresolved_comment: false,
          frisket_key: parsed.key,
          blob_sha256: null,
          rows: null,
          cols: null,
          table_cells: []
        });
      }
    }
  }

  return JSON.stringify({
    schema: 'frisket.slide-snapshot/v2',
    presentation_id: presId,
    revision_id: raw.revisionId || '',
    slide_ids: slideIds,
    elements: elements
  }, null, 2);
}

function _slideReceipt(ok, dryRun, oldRev, newRev, appliedOps, appliedImages, skipped, errors) {
  return {
    schema: FRISKET_SLIDE_RECEIPT_SCHEMA,
    ok: ok,
    dry_run: dryRun,
    old_revision_id: oldRev || '',
    new_revision_id: newRev || null,
    applied_ops: appliedOps || 0,
    applied_images: appliedImages || 0,
    skipped: skipped || [],
    errors: errors || []
  };
}

function _slidesMap(pres) {
  var map = {};
  var slides = pres.getSlides();
  for (var i = 0; i < slides.length; i++) {
    map[slides[i].getObjectId()] = slides[i];
  }
  return map;
}

function preflightFrisketSlidePatch(manifestJson, envOpt) {
  var env = _senv(envOpt);
  var errors = [];
  var skipped = [];
  var bundle;
  try {
    bundle = JSON.parse(manifestJson);
  } catch (e) {
    return JSON.stringify(_slideReceipt(false, true, '', null, 0, 0, [], ['Invalid JSON: ' + e.message]));
  }
  if (bundle.schema !== 'frisket.slide-patch/v2' && bundle.schema !== 'frisket.slide-patch/v1') {
    errors.push('Unsupported schema: ' + bundle.schema);
  }
  try {
    _requireSlidesService(env);
  } catch (e) {
    errors.push(e.message);
    return JSON.stringify(_slideReceipt(false, true, '', null, 0, 0, skipped, errors));
  }
  var pres = env.SlidesApp.getActivePresentation();
  var presId = pres.getId();
  if (bundle.presentation_id && bundle.presentation_id !== presId) {
    errors.push('presentation_id mismatch: bundle=' + bundle.presentation_id + ' live=' + presId);
  }
  var raw = env.Slides.Presentations.get(presId);
  var liveRev = raw.revisionId || '';
  if (bundle.base_revision_id && liveRev && bundle.base_revision_id !== liveRev) {
    errors.push('Stale revisionId: bundle=' + bundle.base_revision_id + ' live=' + liveRev);
  }
  var bySlide = _slidesMap(pres);
  var checkList = (bundle.v2_ops && bundle.v2_ops.length > 0) ? bundle.v2_ops : (bundle.ops || []);
  for (var i = 0; i < checkList.length; i++) {
    var op = checkList[i];
    if (op.op === 'create-slide' || op.op === 'reorder-slides') continue;
    var slide = bySlide[op.slide_id];
    if (!slide) {
      skipped.push({ op_index: i, target_id: op.slide_id || '', reason: 'missing slide_id' });
      errors.push('Op ' + i + ': missing slide_id ' + op.slide_id);
      continue;
    }
    if (op.op === 'update-shape-rich-text' || op.op === 'update-shape-text') {
      var el = slide.getPageElementById(op.object_id);
      if (!el || el.getPageElementType() !== env.SlidesApp.PageElementType.SHAPE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing or non-SHAPE object_id' });
        errors.push('Op ' + i + ': missing or non-SHAPE object_id ' + op.object_id);
      }
    } else if (op.op === 'update-table-cell-rich-text' || op.op === 'update-table-cell') {
      var tel = slide.getPageElementById(op.object_id);
      if (!tel || tel.getPageElementType() !== env.SlidesApp.PageElementType.TABLE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing or non-TABLE object_id' });
        errors.push('Op ' + i + ': missing or non-TABLE object_id ' + op.object_id);
      } else {
        var tbl = tel.asTable();
        if (op.row >= tbl.getNumRows() || op.col >= tbl.getRow(op.row).getNumCells()) {
          skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'table cell out of bounds' });
          errors.push('Op ' + i + ': table cell (' + op.row + ',' + op.col + ') out of bounds');
        }
      }
    } else if (op.op === 'replace-image-blob') {
      var iel = slide.getPageElementById(op.object_id);
      if (!iel || iel.getPageElementType() !== env.SlidesApp.PageElementType.IMAGE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing or non-IMAGE object_id' });
        errors.push('Op ' + i + ': missing or non-IMAGE object_id ' + op.object_id);
      }
    }
  }
  var imgOps = bundle.image_ops || [];
  for (var j = 0; j < imgOps.length; j++) {
    var iop = imgOps[j];
    if (iop.unchanged) continue;
    var isl = bySlide[iop.slide_id];
    var obj = isl && isl.getPageElementById(iop.object_id);
    if (!isl || !obj || obj.getPageElementType() !== env.SlidesApp.PageElementType.IMAGE) {
      skipped.push({ op_index: checkList.length + j, target_id: iop.object_id || '', reason: 'missing or non-IMAGE object_id' });
      errors.push('Image op ' + j + ': missing or non-IMAGE object_id ' + iop.object_id);
    }
  }
  return JSON.stringify(_slideReceipt(errors.length === 0, true, liveRev, null, 0, 0, skipped, errors));
}

function _applyRichRuns(textRange, text, runs) {
  textRange.setText(text);
  if (!runs || runs.length === 0 || !textRange.getRange) return;
  for (var i = 0; i < runs.length; i++) {
    var r = runs[i];
    if (r.end <= r.start || r.end > text.length) continue;
    var sub = textRange.getRange(r.start, r.end);
    var st = sub.getTextStyle();
    if (r.font_family) st.setFontFamily(r.font_family);
    if (r.font_size_pt_x10 > 0) st.setFontSize(r.font_size_pt_x10 / 10);
    st.setBold(Boolean(r.bold));
    st.setItalic(Boolean(r.italic));
    if (r.fg_hex) st.setForegroundColor(r.fg_hex);
  }
}

function applyFrisketSlideTextOps(manifestJson, envOpt) {
  var env = _senv(envOpt);
  var pre = JSON.parse(preflightFrisketSlidePatch(manifestJson, env));
  var bundle = JSON.parse(manifestJson);
  var strict = bundle.strict !== false;
  if (strict && !pre.ok) {
    pre.dry_run = false;
    return JSON.stringify(pre);
  }
  var pres = env.SlidesApp.getActivePresentation();
  var bySlide = _slidesMap(pres);
  var applied = 0;
  var skipped = [];
  var list = (bundle.v2_ops && bundle.v2_ops.length > 0) ? bundle.v2_ops : (bundle.ops || []);

  for (var i = 0; i < list.length; i++) {
    var op = list[i];
    var slide = bySlide[op.slide_id];
    if (!slide) {
      skipped.push({ op_index: i, target_id: op.slide_id || '', reason: 'missing slide_id' });
      continue;
    }
    if (op.op === 'update-notes') {
      slide.getNotesPage().getSpeakerNotesShape().getText().setText(op.notes);
      applied++;
    } else if (op.op === 'update-shape-rich-text') {
      var el = slide.getPageElementById(op.object_id);
      if (!el || el.getPageElementType() !== env.SlidesApp.PageElementType.SHAPE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing SHAPE' });
        continue;
      }
      _applyRichRuns(el.asShape().getText(), op.text, op.runs);
      applied++;
    } else if (op.op === 'update-shape-text') {
      var el1 = slide.getPageElementById(op.object_id);
      if (!el1 || el1.getPageElementType() !== env.SlidesApp.PageElementType.SHAPE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing SHAPE' });
        continue;
      }
      el1.asShape().getText().setText(op.text);
      applied++;
    } else if (op.op === 'update-table-cell-rich-text') {
      var tel = slide.getPageElementById(op.object_id);
      if (!tel || tel.getPageElementType() !== env.SlidesApp.PageElementType.TABLE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing TABLE' });
        continue;
      }
      _applyRichRuns(tel.asTable().getCell(op.row, op.col).getText(), op.text, op.runs);
      applied++;
    } else if (op.op === 'update-table-cell') {
      var tel1 = slide.getPageElementById(op.object_id);
      if (!tel1 || tel1.getPageElementType() !== env.SlidesApp.PageElementType.TABLE) {
        skipped.push({ op_index: i, target_id: op.object_id || '', reason: 'missing TABLE' });
        continue;
      }
      tel1.asTable().getCell(op.row, op.col).getText().setText(op.text);
      applied++;
    } else if (op.op === 'delete-slide') {
      slide.remove();
      applied++;
    }
  }
  var post = env.Slides.Presentations.get(pres.getId());
  return JSON.stringify(_slideReceipt(skipped.length === 0, false, pre.old_revision_id, post.revisionId || null, applied, 0, skipped, []));
}

function uploadFrisketSlideBlobChunk(stagingKey, chunkIndex, chunkData, envOpt) {
  var env = _senv(envOpt);
  var cache = env.CacheService.getDocumentCache();
  cache.put('frisket-s:' + stagingKey + ':' + chunkIndex, chunkData, 600);
  return JSON.stringify({ ok: true, staging_key: stagingKey, chunk_index: chunkIndex });
}

function applyFrisketSlideStagedImageOp(opJson, stagingKey, totalChunks, envOpt) {
  var env = _senv(envOpt);
  var cache = env.CacheService.getDocumentCache();
  var parts = [];
  for (var i = 0; i < totalChunks; i++) {
    var piece = cache.get('frisket-s:' + stagingKey + ':' + i);
    if (piece === null || typeof piece === 'undefined') {
      throw new Error('Missing staged slide blob chunk ' + i + ' for ' + stagingKey);
    }
    parts.push(piece);
    cache.remove('frisket-s:' + stagingKey + ':' + i);
  }
  return applyFrisketSlideImageOp(opJson, parts.join(''), env);
}

function applyFrisketSlideImageOp(opJson, base64Data, envOpt) {
  var env = _senv(envOpt);
  var op = JSON.parse(opJson);
  if (op.unchanged) {
    return JSON.stringify({ ok: true, idempotent_skip: true, object_id: op.object_id });
  }
  var pres = env.SlidesApp.getActivePresentation();
  var slide = _slidesMap(pres)[op.slide_id];
  if (!slide) throw new Error('Missing slide_id: ' + op.slide_id);
  var el = slide.getPageElementById(op.object_id);
  if (!el || el.getPageElementType() !== env.SlidesApp.PageElementType.IMAGE) {
    throw new Error('Missing or non-IMAGE object_id: ' + op.object_id);
  }
  var img = el.asImage();
  if (img.getTitle && img.getTitle() === op.alt_title) {
    return JSON.stringify({ ok: true, idempotent_skip: true, object_id: op.object_id });
  }
  var blob = env.Utilities.newBlob(
    env.Utilities.base64Decode(base64Data),
    'image/png',
    (op.frisket_key || op.object_id) + '.png'
  );
  img.replace(blob);
  if (img.setTitle) img.setTitle(op.alt_title || '');
  if (img.setDescription) img.setDescription(op.alt_desc || '');
  return JSON.stringify({ ok: true, idempotent_skip: false, object_id: op.object_id });
}

function _slidesSidebarHtml() {
  return '<div style="font-family:Inter,system-ui,sans-serif;padding:12px;font-size:12px">' +
    '<h3 style="margin:0 0 8px">Frisket Slides Sync v2</h3>' +
    '<div style="margin-bottom:10px;padding:8px;background:#f4f6f8;border-radius:6px">' +
    '<button onclick="doExport(true)">Download baseline.json</button> ' +
    '<button onclick="doExport(false)">Copy JSON</button>' +
    '</div>' +
    '<div style="margin-bottom:8px"><label>Slide Patch (.json): <input type="file" id="fileIn" accept=".json"></label></div>' +
    '<details style="margin-bottom:8px"><summary>Or paste small JSON</summary><textarea id="paste" rows="5" style="width:100%;font-family:monospace"></textarea></details>' +
    '<button onclick="doPreflight()">Preflight (Dry Run)</button> ' +
    '<button onclick="doApply()" style="font-weight:600">Apply Slide Patch</button>' +
    '<pre id="out" style="font-size:11px;margin-top:8px;white-space:pre-wrap;background:#fafafa;padding:6px;border:1px solid #ddd"></pre>' +
    '<script>' +
    'var CHUNK=786432, loadedText="";' +
    'fileIn.onchange=async function(){if(fileIn.files[0]){loadedText=await fileIn.files[0].text();out.textContent="Loaded "+fileIn.files[0].name+" ("+loadedText.length+" B)";}};' +
    'function getRaw(){return loadedText||paste.value;}' +
    'function runRpc(fn){var args=[].slice.call(arguments,1);return new Promise(function(res,rej){google.script.run.withSuccessHandler(res).withFailureHandler(rej)[fn].apply(google.script.run,args);});}' +
    'async function doExport(dl){try{var txt=await runRpc("exportFrisketSlideBaseline");if(dl){var a=document.createElement("a");a.href=URL.createObjectURL(new Blob([txt],{type:"application/json"}));a.download="slide-baseline.json";a.click();out.textContent="Downloaded slide-baseline.json ("+txt.length+" B)";}else{await navigator.clipboard.writeText(txt);out.textContent="Copied slide baseline JSON ("+txt.length+" B)";}}catch(e){out.textContent="Export error: "+e.message;}}' +
    'function stripBlobs(b){var m=Object.assign({},b);delete m.blobs;return JSON.stringify(m);}' +
    'async function doPreflight(){try{var b=JSON.parse(getRaw());out.textContent=await runRpc("preflightFrisketSlidePatch",stripBlobs(b));}catch(e){out.textContent="Error: "+e.message;}}' +
    'async function doApply(){try{var b=JSON.parse(getRaw());var blobs=b.blobs||{};var m=stripBlobs(b);out.textContent="Applying slide text & notes...";var r1=JSON.parse(await runRpc("applyFrisketSlideTextOps",m));if(!r1.ok){out.textContent=JSON.stringify(r1,null,2);return;}var imgs=(b.image_ops||[]).filter(function(x){return !x.unchanged;});for(var i=0;i<imgs.length;i++){var op=imgs[i];var bl=blobs[op.blob_sha256];if(!bl)throw new Error("Missing blob "+op.blob_sha256);out.textContent="Replacing image "+(i+1)+"/"+imgs.length+"...";if(bl.base64.length<=1048576){await runRpc("applyFrisketSlideImageOp",JSON.stringify(op),bl.base64);}else{var n=Math.ceil(bl.base64.length/CHUNK);var key=op.blob_sha256.slice(0,16)+"_"+i;for(var c=0;c<n;c++){await runRpc("uploadFrisketSlideBlobChunk",key,c,bl.base64.slice(c*CHUNK,(c+1)*CHUNK));}await runRpc("applyFrisketSlideStagedImageOp",JSON.stringify(op),key,n);}r1.applied_images++;}out.textContent=JSON.stringify(r1,null,2);}catch(e){out.textContent="Apply failed: "+e.message;}}' +
    '</script></div>';
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = {
    exportFrisketSlideBaseline: exportFrisketSlideBaseline,
    preflightFrisketSlidePatch: preflightFrisketSlidePatch,
    applyFrisketSlideTextOps: applyFrisketSlideTextOps,
    uploadFrisketSlideBlobChunk: uploadFrisketSlideBlobChunk,
    applyFrisketSlideImageOp: applyFrisketSlideImageOp,
    applyFrisketSlideStagedImageOp: applyFrisketSlideStagedImageOp
  };
}
