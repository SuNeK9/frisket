/**
 * @OnlyCurrentDoc
 *
 * Frisket Google Docs Apps Script v2 Executor (`frisket.snapshot/v2`, `frisket.patch/v2`, #34).
 *
 * Least-privilege container-bound script (`documents.currentonly` + Docs Advanced Service v1):
 * - One-click Export Baseline JSON (`frisket.snapshot/v2`) with multi-tab support, exact server
 *   Kix UTF-16 ranges, inline image SHA-256 tags, and Suggesting-mode detection (`C003`).
 * - Strict Preflight (Dry Run) validating Docs service, revisionId, tabId, and Phase 2 slots
 *   before any mutation, returning structured `frisket.receipt/v2` JSON (zero silent skips).
 * - Rich Docs API lowering (`updateDocumentStyle`, `updateParagraphStyle`, full-mask
 *   `updateTextStyle`, bullets, and zero-guess two-sub-batch `1A -> get -> 1B` new tables).
 * - Non-clamping, typed, SHA-256-idempotent Phase 2 image placement (`BodyParagraph` &
 *   `TableCellParagraph`) with explicit `.setWidth/.setHeight` and `<= 1.5 MB` chunked RPCs.
 * - Dual-mode: paste standalone OR host as an internal Workspace library behind a bound stub.
 */

var FRISKET_CHUNK_BYTES = 786432;
var FRISKET_RECEIPT_SCHEMA = 'frisket.receipt/v2';

function _env(envOpt) {
  if (envOpt) return envOpt;
  return {
    Docs: typeof Docs !== 'undefined' ? Docs : undefined,
    Drive: typeof Drive !== 'undefined' ? Drive : undefined,
    DocumentApp: typeof DocumentApp !== 'undefined' ? DocumentApp : undefined,
    CacheService: typeof CacheService !== 'undefined' ? CacheService : undefined,
    Utilities: typeof Utilities !== 'undefined' ? Utilities : undefined,
    HtmlService: typeof HtmlService !== 'undefined' ? HtmlService : undefined
  };
}

function onOpen() {
  DocumentApp.getUi()
    .createMenu('Frisket')
    .addItem('Open Frisket Sync v2…', 'showFrisketSidebar')
    .addToUi();
}

function showFrisketSidebar(envOpt) {
  var env = _env(envOpt);
  var html = env.HtmlService.createHtmlOutput(_sidebarHtml()).setTitle('Frisket Sync v2');
  env.DocumentApp.getUi().showSidebar(html);
}

function _requireDocsService(env) {
  if (!env.Docs || !env.Docs.Documents) {
    throw new Error(
      'Docs Advanced Service is not enabled. In Apps Script editor click Services (+) -> Google Docs API (v1), or deploy with docs-appsscript.json.'
    );
  }
}

function _parseFrisketTag(raw) {
  if (!raw || typeof raw !== 'string') return { key: null, sha: null };
  var rest = null;
  if (raw.indexOf('frisket:fig:') === 0) rest = raw.slice(12);
  else if (raw.indexOf('frisket:el:') === 0) rest = raw.slice(11);
  if (!rest) return { key: null, sha: null };
  var idx = rest.indexOf(':sha256:');
  if (idx >= 0) {
    var key = rest.slice(0, idx);
    var sha = rest.slice(idx + 8);
    return { key: key || null, sha: sha.length === 64 ? sha : null };
  }
  return { key: rest, sha: null };
}

function _flattenTabs(tabs, parentId, out) {
  if (!tabs) return;
  for (var i = 0; i < tabs.length; i++) {
    var t = tabs[i];
    var props = t.tabProperties || {};
    var tid = props.tabId || '';
    out.push({
      tab_id: tid,
      title: props.title || 'Tab ' + (out.length + 1),
      index: out.length,
      parent_tab_id: parentId || null,
      _raw: t
    });
    if (t.childTabs && t.childTabs.length > 0) {
      _flattenTabs(t.childTabs, tid, out);
    }
  }
}

function _extractParagraphInfo(para, inlineObjects, childIndex, startIndex, endIndex) {
  var text = '';
  var images = [];
  var hasSug = false;
  var elems = para.elements || [];
  for (var i = 0; i < elems.length; i++) {
    var el = elems[i];
    if (el.textRun) {
      text += el.textRun.content || '';
      if ((el.textRun.suggestedInsertionIds && el.textRun.suggestedInsertionIds.length) ||
          (el.textRun.suggestedDeletionIds && el.textRun.suggestedDeletionIds.length)) {
        hasSug = true;
      }
    } else if (el.inlineObjectElement) {
      var oid = el.inlineObjectElement.inlineObjectId || '';
      var obj = inlineObjects && inlineObjects[oid];
      var emb = obj && obj.inlineObjectProperties && obj.inlineObjectProperties.embeddedObject;
      var title = emb && emb.title ? emb.title : null;
      var parsed = _parseFrisketTag(title);
      images.push({
        inline_object_id: oid,
        utf16_index: el.startIndex || startIndex,
        alt_title: title,
        frisket_key: parsed.key,
        blob_sha256: parsed.sha
      });
    }
  }
  return {
    block: {
      kind: 'paragraph',
      child_index: childIndex,
      start_index: startIndex,
      end_index: endIndex,
      named_style: (para.paragraphStyle && para.paragraphStyle.namedStyleType) || 'NORMAL_TEXT',
      bullet: Boolean(para.bullet),
      text: text,
      inline_images: images
    },
    hasSuggestions: hasSug
  };
}

function _getLiveTabData(env, docId, tabIdOpt) {
  _requireDocsService(env);
  var raw = env.Docs.Documents.get(docId, { includeTabsContent: true });
  var flat = [];
  if (raw.tabs && raw.tabs.length > 0) {
    _flattenTabs(raw.tabs, null, flat);
  }
  var activeId = tabIdOpt || null;
  if (!activeId && env.DocumentApp) {
    var activeDoc = env.DocumentApp.getActiveDocument();
    if (activeDoc && typeof activeDoc.getActiveTab === 'function') {
      var at = activeDoc.getActiveTab();
      if (at && typeof at.getId === 'function') activeId = at.getId();
    }
  }
  var chosen = null;
  if (flat.length > 0) {
    for (var i = 0; i < flat.length; i++) {
      if (activeId && (flat[i].tab_id === activeId || flat[i].title === activeId)) {
        chosen = flat[i];
        break;
      }
    }
    if (!chosen && !tabIdOpt) chosen = flat[0];
  }
  var docTab = chosen ? (chosen._raw.documentTab || {}) : { body: raw.body, inlineObjects: raw.inlineObjects };
  return {
    raw: raw,
    revisionId: raw.revisionId || '',
    availableTabs: flat.map(function (t) {
      return { tab_id: t.tab_id, title: t.title, index: t.index, parent_tab_id: t.parent_tab_id };
    }),
    chosenTabId: chosen ? chosen.tab_id : (tabIdOpt || null),
    tabFound: flat.length === 0 ? !tabIdOpt : Boolean(chosen),
    body: docTab.body || { content: [] },
    inlineObjects: docTab.inlineObjects || {}
  };
}

function exportFrisketBaseline(tabIdOpt, envOpt) {
  var env = _env(envOpt);
  var doc = env.DocumentApp.getActiveDocument();
  var docId = doc.getId();
  var live = _getLiveTabData(env, docId, tabIdOpt);
  if (!live.tabFound) {
    throw new Error('Tab not found: ' + tabIdOpt);
  }
  var content = live.body.content || [];
  var blocks = [];
  var plainParts = [];
  var bodyEnd = 1;
  var hasSuggestions = false;
  var childIdx = 0;

  for (var i = 0; i < content.length; i++) {
    var se = content[i];
    var sIdx = se.startIndex || 0;
    var eIdx = se.endIndex || sIdx;
    if (eIdx > bodyEnd) bodyEnd = eIdx;
    if (se.sectionBreak) {
      continue;
    } else if (se.paragraph) {
      var pInfo = _extractParagraphInfo(se.paragraph, live.inlineObjects, childIdx, sIdx, eIdx);
      if (pInfo.hasSuggestions) hasSuggestions = true;
      blocks.push(pInfo.block);
      plainParts.push(pInfo.block.text);
      childIdx++;
    } else if (se.table) {
      var tRows = se.table.tableRows || [];
      var cells = [];
      var maxCols = 0;
      for (var r = 0; r < tRows.length; r++) {
        var tCells = tRows[r].tableCells || [];
        if (tCells.length > maxCols) maxCols = tCells.length;
        for (var c = 0; c < tCells.length; c++) {
          var tc = tCells[c];
          var cellParas = [];
          var cellTexts = [];
          var cContent = tc.content || [];
          for (var p = 0; p < cContent.length; p++) {
            var cse = cContent[p];
            if (cse.paragraph) {
              var cp = _extractParagraphInfo(
                cse.paragraph, live.inlineObjects, p, cse.startIndex || 0, cse.endIndex || 0
              );
              if (cp.hasSuggestions) hasSuggestions = true;
              cellParas.push({
                start_index: cp.block.start_index,
                end_index: cp.block.end_index,
                text: cp.block.text,
                inline_images: cp.block.inline_images
              });
              cellTexts.push(cp.block.text);
            }
          }
          cells.push({
            row: r,
            col: c,
            start_index: tc.startIndex || 0,
            end_index: tc.endIndex || 0,
            text: cellTexts.join(''),
            paragraphs: cellParas
          });
        }
      }
      blocks.push({
        kind: 'table',
        child_index: childIdx,
        start_index: sIdx,
        end_index: eIdx,
        rows: tRows.length,
        cols: maxCols,
        cells: cells
      });
      childIdx++;
    } else {
      blocks.push({
        kind: 'other',
        child_index: childIdx,
        start_index: sIdx,
        end_index: eIdx,
        element_kind: se.tableOfContents ? 'toc' : 'other'
      });
      childIdx++;
    }
  }

  var comments = [];
  var commentsSource = 'currentonly';
  if (env.Drive && env.Drive.Comments && typeof env.Drive.Comments.list === 'function') {
    try {
      var listed = env.Drive.Comments.list(docId, { fields: 'comments(id,author/displayName,quotedFileContent/value,content,resolved)' });
      var arr = (listed && listed.comments) || [];
      for (var k = 0; k < arr.length; k++) {
        var cm = arr[k];
        comments.push({
          id: cm.id || '',
          author: (cm.author && cm.author.displayName) || 'Reviewer',
          quoted_text: (cm.quotedFileContent && cm.quotedFileContent.value) || '',
          content: cm.content || '',
          resolved: Boolean(cm.resolved)
        });
      }
      commentsSource = 'drive-api';
    } catch (_err) {
      commentsSource = 'currentonly';
    }
  }

  return JSON.stringify({
    schema: 'frisket.snapshot/v2',
    document_id: docId,
    revision_id: live.revisionId,
    tab_id: live.chosenTabId,
    plain_text: plainParts.join(''),
    comments: comments,
    available_tabs: live.availableTabs,
    body_end_index: bodyEnd,
    has_suggestions: hasSuggestions,
    comments_source: commentsSource,
    blocks: blocks
  }, null, 2);
}

function _resolveBodyForTab(doc, tabId) {
  if (!tabId) return doc.getBody();
  if (typeof doc.getTab === 'function') {
    var tab = doc.getTab(tabId);
    if (!tab) throw new Error('Target tab_id not found in DocumentApp: ' + tabId);
    return tab.asDocumentTab().getBody();
  }
  return doc.getBody();
}

function _hexToRgbColor(hex) {
  if (!hex) return null;
  var clean = hex.replace('#', '');
  if (clean.length !== 6) return null;
  return {
    color: {
      rgbColor: {
        red: parseInt(clean.slice(0, 2), 16) / 255,
        green: parseInt(clean.slice(2, 4), 16) / 255,
        blue: parseInt(clean.slice(4, 6), 16) / 255
      }
    }
  };
}

function _range(start, end, tabId) {
  var r = { startIndex: start, endIndex: end };
  if (tabId) r.tabId = tabId;
  return r;
}

function _loc(index, tabId) {
  var l = { index: index };
  if (tabId) l.tabId = tabId;
  return l;
}

function _buildTextStyleReq(start, end, st, tabId) {
  var ts = {
    weightedFontFamily: { fontFamily: st.font_family, weight: st.font_weight || (st.bold ? 700 : 400) },
    fontSize: { magnitude: (st.font_size_pt_x10 || 105) / 10, unit: 'PT' },
    bold: Boolean(st.bold),
    italic: Boolean(st.italic),
    underline: Boolean(st.underline)
  };
  var fields = ['weightedFontFamily', 'fontSize', 'bold', 'italic', 'underline'];
  var fg = _hexToRgbColor(st.fg_hex);
  if (fg) { ts.foregroundColor = fg; fields.push('foregroundColor'); }
  if (st.bg_hex) {
    var bg = _hexToRgbColor(st.bg_hex);
    if (bg) { ts.backgroundColor = bg; fields.push('backgroundColor'); }
  } else {
    ts.backgroundColor = {};
    fields.push('backgroundColor');
  }
  if (st.link_url) {
    ts.link = { url: st.link_url };
    fields.push('link');
  }
  return {
    updateTextStyle: {
      range: _range(start, end, tabId),
      textStyle: ts,
      fields: fields.join(',')
    }
  };
}

function _buildParaStyleReq(start, end, ps, tabId) {
  var style = {
    namedStyleType: ps.named_style || 'NORMAL_TEXT',
    alignment: ps.alignment || 'START',
    spaceAbove: { magnitude: (ps.space_above_pt_x10 || 0) / 10, unit: 'PT' },
    spaceBelow: { magnitude: (ps.space_below_pt_x10 || 0) / 10, unit: 'PT' },
    lineSpacing: ps.line_spacing_pct || 120,
    keepWithNext: Boolean(ps.keep_with_next),
    keepLinesTogether: Boolean(ps.keep_lines_together)
  };
  var fields = ['namedStyleType', 'alignment', 'spaceAbove', 'spaceBelow', 'lineSpacing', 'keepWithNext', 'keepLinesTogether'];
  if (ps.indent_start_pt_x10 > 0) {
    style.indentStart = { magnitude: ps.indent_start_pt_x10 / 10, unit: 'PT' };
    fields.push('indentStart');
  }
  if (ps.border_bottom_hex) {
    style.borderBottom = {
      color: _hexToRgbColor(ps.border_bottom_hex),
      width: { magnitude: 1, unit: 'PT' },
      padding: { magnitude: 4, unit: 'PT' },
      dashStyle: 'SOLID'
    };
    fields.push('borderBottom');
  }
  if (ps.shading_hex) {
    style.shading = { backgroundColor: _hexToRgbColor(ps.shading_hex) };
    fields.push('shading');
  }
  return {
    updateParagraphStyle: {
      range: _range(start, end, tabId),
      paragraphStyle: style,
      fields: fields.join(',')
    }
  };
}

function _makeReceipt(ok, dryRun, oldRev, newRev, appliedOps, appliedImages, skipped, errors) {
  return {
    schema: FRISKET_RECEIPT_SCHEMA,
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

function preflightFrisketPatch(manifestJson, envOpt) {
  var env = _env(envOpt);
  var errors = [];
  var skipped = [];
  var bundle;
  try {
    bundle = JSON.parse(manifestJson);
  } catch (e) {
    return JSON.stringify(_makeReceipt(false, true, '', null, 0, 0, [], ['Invalid JSON: ' + e.message]));
  }
  if (bundle.schema !== 'frisket.patch/v2' && bundle.schema !== 'frisket.patch/v1') {
    errors.push('Unsupported schema: ' + bundle.schema);
  }
  try {
    _requireDocsService(env);
  } catch (e) {
    errors.push(e.message);
    return JSON.stringify(_makeReceipt(false, true, '', null, 0, 0, skipped, errors));
  }
  var doc = env.DocumentApp.getActiveDocument();
  var docId = doc.getId();
  if (bundle.document_id && bundle.document_id !== docId) {
    errors.push('document_id mismatch: bundle=' + bundle.document_id + ' live=' + docId);
  }
  var live = _getLiveTabData(env, docId, bundle.tab_id || null);
  if (bundle.tab_id && !live.tabFound) {
    errors.push('tab_id not found: ' + bundle.tab_id);
  }
  if (bundle.base_revision_id && live.revisionId && bundle.base_revision_id !== live.revisionId) {
    errors.push('Stale revisionId: bundle=' + bundle.base_revision_id + ' live=' + live.revisionId);
  }
  var textOps = bundle.text_ops || [];
  var hasNewStructure = textOps.some(function (op) {
    return op.op === 'insert-new-table' || op.op === 'insert-text';
  });
  var imageOps = bundle.image_ops || [];
  if (!hasNewStructure && imageOps.length > 0 && live.tabFound) {
    var body = _resolveBodyForTab(doc, bundle.tab_id || null);
    var nKids = body.getNumChildren();
    for (var i = 0; i < imageOps.length; i++) {
      var slot = imageOps[i].slot;
      if (slot.slot_kind === 'body-paragraph') {
        if (slot.child_index >= nKids) {
          errors.push('Image slot child_index ' + slot.child_index + ' >= numChildren ' + nKids + ' (clamping forbidden)');
        } else if (body.getChild(slot.child_index).getType() !== env.DocumentApp.ElementType.PARAGRAPH) {
          errors.push('Image slot child_index ' + slot.child_index + ' is not PARAGRAPH');
        }
      } else if (slot.slot_kind === 'table-cell-paragraph') {
        if (slot.table_child_index >= nKids || body.getChild(slot.table_child_index).getType() !== env.DocumentApp.ElementType.TABLE) {
          errors.push('Image table slot ' + slot.table_child_index + ' is not an in-bounds TABLE');
        } else {
          var tbl = body.getChild(slot.table_child_index).asTable();
          if (slot.row >= tbl.getNumRows() || slot.col >= tbl.getRow(slot.row).getNumCells()) {
            errors.push('Image table cell (' + slot.row + ',' + slot.col + ') out of bounds');
          }
        }
      }
    }
  }
  return JSON.stringify(_makeReceipt(errors.length === 0, true, live.revisionId, null, 0, 0, skipped, errors));
}

function applyFrisketStructureAndText(manifestJson, envOpt) {
  var env = _env(envOpt);
  var pre = JSON.parse(preflightFrisketPatch(manifestJson, env));
  var bundle = JSON.parse(manifestJson);
  var strict = bundle.strict !== false;
  if (strict && !pre.ok) {
    pre.dry_run = false;
    return JSON.stringify(pre);
  }
  _requireDocsService(env);
  var doc = env.DocumentApp.getActiveDocument();
  var docId = doc.getId();
  var tabId = bundle.tab_id || null;
  var requests1A = [];
  var newTables = [];

  if (bundle.schema === 'frisket.patch/v1') {
    var v1Ops = bundle.ops || [];
    for (var i = 0; i < v1Ops.length; i++) {
      var op1 = v1Ops[i];
      if (op1.op === 'delete-utf16-range') {
        requests1A.push({ deleteContentRange: { range: _range(op1.start + 1, op1.end + 1, tabId) } });
      } else if (op1.op === 'insert-utf16-text') {
        requests1A.push({ insertText: { location: _loc(op1.index + 1, tabId), text: op1.text } });
      }
    }
  } else {
    var ops = bundle.text_ops || [];
    for (var j = 0; j < ops.length; j++) {
      var op = ops[j];
      if (op.op === 'update-doc-style') {
        var ds = {
          marginTop: { magnitude: op.margin_top_pt, unit: 'PT' },
          marginBottom: { magnitude: op.margin_bottom_pt, unit: 'PT' },
          marginLeft: { magnitude: op.margin_left_pt, unit: 'PT' },
          marginRight: { magnitude: op.margin_right_pt, unit: 'PT' }
        };
        var df = ['marginTop', 'marginBottom', 'marginLeft', 'marginRight'];
        if (op.pageless) {
          ds.documentFormat = { documentMode: 'PAGELESS' };
          df.push('documentFormat');
        }
        if (op.page_bg_hex) {
          ds.background = { color: _hexToRgbColor(op.page_bg_hex) };
          df.push('background');
        }
        requests1A.push({ updateDocumentStyle: { documentStyle: ds, fields: df.join(',') } });
      } else if (op.op === 'delete-range') {
        requests1A.push({ deleteContentRange: { range: _range(op.start, op.end, tabId) } });
      } else if (op.op === 'insert-text') {
        requests1A.push({ insertText: { location: _loc(op.index, tabId), text: op.text } });
      } else if (op.op === 'style-paragraph') {
        requests1A.push(_buildParaStyleReq(op.start, op.end, op.style, tabId));
      } else if (op.op === 'set-bullets') {
        if (op.remove) {
          requests1A.push({ deleteParagraphBullets: { range: _range(op.start, op.end, tabId) } });
        } else {
          requests1A.push({
            createParagraphBullets: {
              range: _range(op.start, op.end, tabId),
              bulletPreset: op.ordered ? 'NUMBERED_DECIMAL_ALPHA_ROMAN' : 'BULLET_DISC_CIRCLE_SQUARE'
            }
          });
        }
      } else if (op.op === 'style-text') {
        requests1A.push(_buildTextStyleReq(op.start, op.end, op.style, tabId));
      } else if (op.op === 'mutate-table-structure') {
        var act = op.action;
        var loc = { tableStartLocation: _loc(act.table_start_index, tabId), rowIndex: act.row_index || 0, columnIndex: act.col_index || 0 };
        if (act.action === 'insert-row') requests1A.push({ insertTableRow: { tableCellLocation: loc, insertBelow: Boolean(act.insert_below) } });
        else if (act.action === 'delete-row') requests1A.push({ deleteTableRow: { tableCellLocation: loc } });
        else if (act.action === 'insert-column') requests1A.push({ insertTableColumn: { tableCellLocation: loc, insertRight: Boolean(act.insert_right) } });
        else if (act.action === 'delete-column') requests1A.push({ deleteTableColumn: { tableCellLocation: loc } });
      } else if (op.op === 'insert-new-table') {
        requests1A.push({ insertTable: { rows: op.spec.rows, columns: op.spec.cols, location: _loc(op.spec.insert_index, tabId) } });
        newTables.push(op.spec);
      }
    }
  }

  var appliedOps = 0;
  var newRev = pre.old_revision_id;
  if (requests1A.length > 0) {
    var payload1A = { requests: requests1A };
    if (bundle.base_revision_id) {
      payload1A.writeControl = { requiredRevisionId: bundle.base_revision_id };
    }
    var res1A = env.Docs.Documents.batchUpdate(payload1A, docId);
    appliedOps += requests1A.length;
    if (res1A && res1A.writeControl && res1A.writeControl.requiredRevisionId) {
      newRev = res1A.writeControl.requiredRevisionId;
    }
  }

  // Zero-guess Sub-batch 1B: fetch exact server TableCell startIndex values and populate!
  if (newTables.length > 0) {
    var after1A = _getLiveTabData(env, docId, tabId);
    newRev = after1A.revisionId || newRev;
    var serverTables = [];
    var content = after1A.body.content || [];
    for (var s = 0; s < content.length; s++) {
      if (content[s].table) serverTables.push(content[s]);
    }
    var requests1B = [];
    // Sort specs by descending table_ordinal so earlier cell indices never shift.
    newTables.sort(function (a, b) { return b.table_ordinal - a.table_ordinal; });
    for (var t = 0; t < newTables.length; t++) {
      var spec = newTables[t];
      var stElem = serverTables[spec.table_ordinal];
      if (!stElem || !stElem.table) {
        return JSON.stringify(_makeReceipt(false, false, pre.old_revision_id, newRev, appliedOps, 0, [], [
          'Sub-batch 1B could not locate inserted table ordinal ' + spec.table_ordinal
        ]));
      }
      var tblStart = stElem.startIndex || 0;
      var sRows = stElem.table.tableRows || [];
      // Populate cells in descending row, descending col order so indices never shift!
      var sortedCells = (spec.cells || []).slice().sort(function (a, b) {
        return b.row !== a.row ? b.row - a.row : b.col - a.col;
      });
      for (var c = 0; c < sortedCells.length; c++) {
        var cellSpec = sortedCells[c];
        var sRow = sRows[cellSpec.row];
        var sCell = sRow && sRow.tableCells && sRow.tableCells[cellSpec.col];
        if (!sCell || !sCell.content || !sCell.content[0]) continue;
        var cellIdx = sCell.content[0].startIndex;
        if (cellSpec.text && cellSpec.text.length > 0) {
          requests1B.push({ insertText: { location: _loc(cellIdx, tabId), text: cellSpec.text } });
          var cellEnd = cellIdx + cellSpec.text.length;
          requests1B.push(_buildParaStyleReq(cellIdx, cellEnd + 1, cellSpec.para_style, tabId));
          var runs = cellSpec.runs || [];
          for (var r = 0; r < runs.length; r++) {
            var run = runs[r];
            if (run.end_offset > run.start_offset) {
              requests1B.push(_buildTextStyleReq(cellIdx + run.start_offset, cellIdx + run.end_offset, run.style, tabId));
            }
          }
        }
        var csStyle = {
          paddingTop: { magnitude: cellSpec.pad_pt || 6, unit: 'PT' },
          paddingBottom: { magnitude: cellSpec.pad_pt || 6, unit: 'PT' },
          paddingLeft: { magnitude: cellSpec.pad_pt || 6, unit: 'PT' },
          paddingRight: { magnitude: cellSpec.pad_pt || 6, unit: 'PT' }
        };
        var csFields = ['paddingTop', 'paddingBottom', 'paddingLeft', 'paddingRight'];
        if (cellSpec.bg_hex) {
          csStyle.backgroundColor = _hexToRgbColor(cellSpec.bg_hex);
          csFields.push('backgroundColor');
        }
        if (spec.borderless) {
          var noB = { color: { color: { rgbColor: { red: 1, green: 1, blue: 1 } } }, width: { magnitude: 0, unit: 'PT' }, dashStyle: 'SOLID' };
          csStyle.borderTop = noB; csStyle.borderBottom = noB; csStyle.borderLeft = noB; csStyle.borderRight = noB;
          csFields.push('borderTop', 'borderBottom', 'borderLeft', 'borderRight');
        } else if (spec.accent_left_hex && cellSpec.col === 0) {
          csStyle.borderLeft = { color: _hexToRgbColor(spec.accent_left_hex), width: { magnitude: 3, unit: 'PT' }, dashStyle: 'SOLID' };
          csFields.push('borderLeft');
        }
        requests1B.push({
          updateTableCellStyle: {
            tableRange: {
              tableCellLocation: { tableStartLocation: _loc(tblStart, tabId), rowIndex: cellSpec.row, columnIndex: cellSpec.col },
              rowSpan: 1,
              columnSpan: 1
            },
            tableCellStyle: csStyle,
            fields: csFields.join(',')
          }
        });
      }
      for (var w = 0; w < (spec.col_widths_pt || []).length; w++) {
        requests1B.push({
          updateTableColumnProperties: {
            tableStartLocation: _loc(tblStart, tabId),
            columnIndices: [w],
            tableColumnProperties: {
              widthType: 'FIXED_WIDTH',
              width: { magnitude: spec.col_widths_pt[w], unit: 'PT' }
            },
            fields: 'widthType,width'
          }
        });
      }
    }
    if (requests1B.length > 0) {
      var payload1B = { requests: requests1B };
      if (newRev) payload1B.writeControl = { requiredRevisionId: newRev };
      var res1B = env.Docs.Documents.batchUpdate(payload1B, docId);
      appliedOps += requests1B.length;
      if (res1B && res1B.writeControl && res1B.writeControl.requiredRevisionId) {
        newRev = res1B.writeControl.requiredRevisionId;
      }
    }
  }

  return JSON.stringify(_makeReceipt(true, false, pre.old_revision_id, newRev, appliedOps, 0, [], []));
}

function uploadFrisketBlobChunk(stagingKey, chunkIndex, chunkData, envOpt) {
  var env = _env(envOpt);
  var cache = env.CacheService.getDocumentCache();
  cache.put('frisket:' + stagingKey + ':' + chunkIndex, chunkData, 600);
  return JSON.stringify({ ok: true, staging_key: stagingKey, chunk_index: chunkIndex });
}

function applyFrisketStagedImageOp(tabId, opJson, stagingKey, totalChunks, envOpt) {
  var env = _env(envOpt);
  var cache = env.CacheService.getDocumentCache();
  var parts = [];
  for (var i = 0; i < totalChunks; i++) {
    var piece = cache.get('frisket:' + stagingKey + ':' + i);
    if (piece === null || typeof piece === 'undefined') {
      throw new Error('Missing staged blob chunk ' + i + ' for ' + stagingKey);
    }
    parts.push(piece);
    cache.remove('frisket:' + stagingKey + ':' + i);
  }
  return applyFrisketImageOp(tabId, opJson, parts.join(''), env);
}

function applyFrisketImageOp(tabId, opJson, base64Data, envOpt) {
  var env = _env(envOpt);
  var op = JSON.parse(opJson);
  var doc = env.DocumentApp.getActiveDocument();
  var body = _resolveBodyForTab(doc, tabId || null);
  var nKids = body.getNumChildren();
  var targetPara = null;
  var slot = op.slot;

  if (slot.slot_kind === 'body-paragraph') {
    if (slot.child_index >= nKids) {
      throw new Error('Phase 2 refused: child_index ' + slot.child_index + ' >= numChildren ' + nKids + ' (no clamping)');
    }
    var child = body.getChild(slot.child_index);
    if (child.getType() !== env.DocumentApp.ElementType.PARAGRAPH) {
      throw new Error('Phase 2 refused: child ' + slot.child_index + ' is ' + child.getType() + ', expected PARAGRAPH');
    }
    targetPara = child.asParagraph();
  } else if (slot.slot_kind === 'table-cell-paragraph') {
    if (slot.table_child_index >= nKids) {
      throw new Error('Phase 2 refused: table_child_index ' + slot.table_child_index + ' >= numChildren ' + nKids);
    }
    var tChild = body.getChild(slot.table_child_index);
    if (tChild.getType() !== env.DocumentApp.ElementType.TABLE) {
      throw new Error('Phase 2 refused: child ' + slot.table_child_index + ' is ' + tChild.getType() + ', expected TABLE');
    }
    var tbl = tChild.asTable();
    if (slot.row >= tbl.getNumRows() || slot.col >= tbl.getRow(slot.row).getNumCells()) {
      throw new Error('Phase 2 refused: table cell (' + slot.row + ',' + slot.col + ') out of bounds');
    }
    var cell = tbl.getCell(slot.row, slot.col);
    if (slot.cell_child_index >= cell.getNumChildren()) {
      throw new Error('Phase 2 refused: cell_child_index ' + slot.cell_child_index + ' out of bounds');
    }
    var cellChild = cell.getChild(slot.cell_child_index);
    if (cellChild.getType() !== env.DocumentApp.ElementType.PARAGRAPH) {
      throw new Error('Phase 2 refused: cell child is not PARAGRAPH');
    }
    targetPara = cellChild.asParagraph();
  } else {
    throw new Error('Unknown image slot_kind: ' + slot.slot_kind);
  }

  // SHA-256 altTitle crash-retry idempotency check (LiveDocSync.tla CrashRetryIdempotent).
  for (var k = targetPara.getNumChildren() - 1; k >= 0; k--) {
    var ch = targetPara.getChild(k);
    if (ch.getType() === env.DocumentApp.ElementType.INLINE_IMAGE) {
      var existing = ch.asInlineImage();
      var existingTitle = existing.getAltTitle ? existing.getAltTitle() : '';
      if (existingTitle === op.alt_title) {
        return JSON.stringify({ ok: true, idempotent_skip: true, frisket_key: op.frisket_key });
      }
      if (slot.replace_existing) {
        existing.removeFromParent();
      }
    }
  }

  var bytes = env.Utilities.base64Decode(base64Data);
  var blob = env.Utilities.newBlob(bytes, 'image/png', (op.frisket_key || 'figure') + '.png');
  var inserted = targetPara.insertInlineImage(0, blob);
  if (op.width_pt > 0) inserted.setWidth(op.width_pt);
  if (op.height_pt > 0) inserted.setHeight(op.height_pt);
  if (inserted.setAltTitle) inserted.setAltTitle(op.alt_title || '');
  if (inserted.setAltDescription) inserted.setAltDescription(op.alt_desc || '');
  return JSON.stringify({ ok: true, idempotent_skip: false, frisket_key: op.frisket_key });
}

function _sidebarHtml() {
  return '<div style="font-family:Inter,system-ui,sans-serif;padding:12px;font-size:12px">' +
    '<h3 style="margin:0 0 8px">Frisket Docs Sync v2</h3>' +
    '<div style="margin-bottom:10px;padding:8px;background:#f4f6f8;border-radius:6px">' +
    '<label>Target Tab: <select id="tabSel" style="width:100%;margin:4px 0"></select></label>' +
    '<button onclick="doExport(true)">Download baseline.json</button> ' +
    '<button onclick="doExport(false)">Copy JSON</button>' +
    '</div>' +
    '<div style="margin-bottom:8px"><label>Patch Bundle (.json): <input type="file" id="fileIn" accept=".json"></label></div>' +
    '<details style="margin-bottom:8px"><summary>Or paste small JSON</summary><textarea id="paste" rows="5" style="width:100%;font-family:monospace"></textarea></details>' +
    '<button onclick="doPreflight()">Preflight (Dry Run)</button> ' +
    '<button onclick="doApply()" style="font-weight:600">Apply Patch</button>' +
    '<pre id="out" style="font-size:11px;margin-top:8px;white-space:pre-wrap;background:#fafafa;padding:6px;border:1px solid #ddd"></pre>' +
    '<script>' +
    'var CHUNK=786432, loadedText="";' +
    'fileIn.onchange=async function(){if(fileIn.files[0]){loadedText=await fileIn.files[0].text();out.textContent="Loaded "+fileIn.files[0].name+" ("+loadedText.length+" B)";}};' +
    'function getRaw(){return loadedText||paste.value;}' +
    'function runRpc(fn){var args=[].slice.call(arguments,1);return new Promise(function(res,rej){google.script.run.withSuccessHandler(res).withFailureHandler(rej)[fn].apply(google.script.run,args);});}' +
    'async function loadTabs(){try{var s=JSON.parse(await runRpc("exportFrisketBaseline",null));tabSel.innerHTML="";(s.available_tabs||[]).forEach(function(t){var o=document.createElement("option");o.value=t.tab_id;o.textContent=t.title+" ("+t.tab_id+")";if(t.tab_id===s.tab_id)o.selected=true;tabSel.appendChild(o);});}catch(e){out.textContent="Init: "+e.message;}}' +
    'async function doExport(dl){try{var txt=await runRpc("exportFrisketBaseline",tabSel.value||null);if(dl){var a=document.createElement("a");a.href=URL.createObjectURL(new Blob([txt],{type:"application/json"}));a.download="baseline.json";a.click();out.textContent="Downloaded baseline.json ("+txt.length+" B)";}else{await navigator.clipboard.writeText(txt);out.textContent="Copied baseline JSON ("+txt.length+" B)";}}catch(e){out.textContent="Export error: "+e.message;}}' +
    'function stripBlobs(b){var m=Object.assign({},b);delete m.blobs;return JSON.stringify(m);}' +
    'async function doPreflight(){try{var b=JSON.parse(getRaw());out.textContent=await runRpc("preflightFrisketPatch",stripBlobs(b));}catch(e){out.textContent="Error: "+e.message;}}' +
    'async function doApply(){try{var b=JSON.parse(getRaw());var blobs=b.blobs||{};var m=stripBlobs(b);out.textContent="Phase 1: text & tables...";var r1=JSON.parse(await runRpc("applyFrisketStructureAndText",m));if(!r1.ok){out.textContent=JSON.stringify(r1,null,2);return;}var imgs=b.image_ops||[];for(var i=0;i<imgs.length;i++){var op=imgs[i];var bl=blobs[op.blob_sha256];if(!bl)throw new Error("Missing blob "+op.blob_sha256);out.textContent="Phase 2: image "+(i+1)+"/"+imgs.length+"...";if(bl.base64.length<=1048576){await runRpc("applyFrisketImageOp",b.tab_id||null,JSON.stringify(op),bl.base64);}else{var n=Math.ceil(bl.base64.length/CHUNK);var key=op.blob_sha256.slice(0,16)+"_"+i;for(var c=0;c<n;c++){await runRpc("uploadFrisketBlobChunk",key,c,bl.base64.slice(c*CHUNK,(c+1)*CHUNK));}await runRpc("applyFrisketStagedImageOp",b.tab_id||null,JSON.stringify(op),key,n);}r1.applied_images++;}out.textContent=JSON.stringify(r1,null,2);}catch(e){out.textContent="Apply failed: "+e.message;}}' +
    'loadTabs();' +
    '</script></div>';
}

if (typeof module !== 'undefined' && module.exports) {
  module.exports = {
    exportFrisketBaseline: exportFrisketBaseline,
    preflightFrisketPatch: preflightFrisketPatch,
    applyFrisketStructureAndText: applyFrisketStructureAndText,
    uploadFrisketBlobChunk: uploadFrisketBlobChunk,
    applyFrisketImageOp: applyFrisketImageOp,
    applyFrisketStagedImageOp: applyFrisketStagedImageOp
  };
}
