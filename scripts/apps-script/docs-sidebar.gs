/**
 * @OnlyCurrentDoc
 *
 * Frisket Hybrid Google Docs Patch Executor (`frisket.patch/v1`, #18).
 *
 * Least-privilege container-bound Apps Script (`documents.currentonly`):
 * - Phase 1: Applies minimal UTF-16 `deleteContentRange` / `insertText` edits via
 *   `Docs.Documents.batchUpdate` guarded by `writeControl.requiredRevisionId`.
 * - Phase 2: Inserts crisp 3x PNG figure blobs via `DocumentApp.insertImage(blob)`
 *   (no public HTTPS image URLs needed in enterprise Google Workspace).
 */

function onOpen() {
  DocumentApp.getUi()
    .createMenu('Frisket')
    .addItem('Apply Patch Bundle…', 'showFrisketSidebar')
    .addToUi();
}

function showFrisketSidebar() {
  var html = HtmlService.createHtmlOutput(
    '<div style="font-family:Inter,sans-serif;padding:12px">' +
    '<h3>Frisket Patch Executor</h3>' +
    '<textarea id="p" rows="12" style="width:100%;font-family:monospace"></textarea>' +
    '<button onclick="run()" style="margin-top:8px;padding:6px 12px">Apply Comment-Safe Patch</button>' +
    '<pre id="out" style="font-size:11px;margin-top:8px"></pre>' +
    '<script>function run(){google.script.run.withSuccessHandler(r=>out.textContent=r).applyFrisketPatch(p.value);}</script>' +
    '</div>'
  ).setTitle('Frisket Sync');
  DocumentApp.getUi().showSidebar(html);
}

function applyFrisketPatch(jsonText) {
  var bundle = JSON.parse(jsonText);
  if (bundle.schema !== 'frisket.patch/v1') {
    throw new Error('Unsupported schema: ' + bundle.schema);
  }
  var doc = DocumentApp.getActiveDocument();
  var docId = doc.getId();
  var requests = [];
  var imageOps = [];

  for (var i = 0; i < bundle.ops.length; i++) {
    var op = bundle.ops[i];
    if (op.op === 'delete-utf16-range') {
      requests.push({
        deleteContentRange: {
          range: { startIndex: op.start + 1, endIndex: op.end + 1 }
        }
      });
    } else if (op.op === 'insert-utf16-text') {
      requests.push({
        insertText: {
          location: { index: op.index + 1 },
          text: op.text
        }
      });
    } else if (op.op === 'insert-image-blob') {
      imageOps.push(op);
    }
  }

  if (requests.length > 0 && typeof Docs !== 'undefined') {
    Docs.Documents.batchUpdate({
      requests: requests,
      writeControl: { requiredRevisionId: bundle.base_revision_id }
    }, docId);
  }

  var body = doc.getBody();
  for (var j = 0; j < imageOps.length; j++) {
    var img = imageOps[j];
    var bytes = Utilities.base64Decode(img.base64);
    var blob = Utilities.newBlob(bytes, img.mime || 'image/png', 'frisket-figure.png');
    var para = body.getChild(Math.min(img.paragraph_index, body.getNumChildren() - 1)).asParagraph();
    para.insertInlineImage(0, blob);
  }

  return 'Applied ' + requests.length + ' UTF-16 op(s) and ' + imageOps.length + ' blob image(s).';
}
