/**
 * @OnlyCurrentDoc
 *
 * Frisket Object-ID Google Slides Patch Executor (`frisket.slide-patch/v1`, #29).
 *
 * Least-privilege container-bound Apps Script (`presentations.currentonly`):
 * - Updates text boxes and table cells in-place by `objectId`.
 * - Replaces 3x Tympan/raster figures in-place via `image.replace(blob)`,
 *   preserving `objectId` and every anchored reviewer comment with zero public URLs.
 */

function onOpen() {
  SlidesApp.getUi()
    .createMenu('Frisket')
    .addItem('Apply Slide Patch Bundle…', 'showFrisketSlidesSidebar')
    .addToUi();
}

function showFrisketSlidesSidebar() {
  var html = HtmlService.createHtmlOutput(
    '<div style="font-family:Inter,sans-serif;padding:12px">' +
    '<h3>Frisket Slides Sync</h3>' +
    '<textarea id="p" rows="12" style="width:100%;font-family:monospace"></textarea>' +
    '<button onclick="run()" style="margin-top:8px;padding:6px 12px">Apply Object-ID Patch</button>' +
    '<pre id="out" style="font-size:11px;margin-top:8px"></pre>' +
    '<script>function run(){google.script.run.withSuccessHandler(r=>out.textContent=r).applyFrisketSlidePatch(p.value);}</script>' +
    '</div>'
  ).setTitle('Frisket Slides');
  SlidesApp.getUi().showSidebar(html);
}

function applyFrisketSlidePatch(jsonText) {
  var bundle = JSON.parse(jsonText);
  if (bundle.schema !== 'frisket.slide-patch/v1') {
    throw new Error('Unsupported schema: ' + bundle.schema);
  }
  var pres = SlidesApp.getActivePresentation();
  var slidesById = {};
  var slides = pres.getSlides();
  for (var s = 0; s < slides.length; s++) {
    slidesById[slides[s].getObjectId()] = slides[s];
  }

  var applied = 0;
  for (var i = 0; i < bundle.ops.length; i++) {
    var op = bundle.ops[i];
    var slide = slidesById[op.slide_id];
    if (!slide) continue;

    if (op.op === 'update-notes') {
      slide.getNotesPage().getSpeakerNotesShape().getText().setText(op.notes);
      applied++;
    } else if (op.op === 'update-shape-text') {
      var el = slide.getPageElementById(op.object_id);
      if (el && el.getPageElementType() === SlidesApp.PageElementType.SHAPE) {
        el.asShape().getText().setText(op.text);
        applied++;
      }
    } else if (op.op === 'replace-image-blob') {
      var imgEl = slide.getPageElementById(op.object_id);
      if (imgEl && imgEl.getPageElementType() === SlidesApp.PageElementType.IMAGE) {
        var blob = Utilities.newBlob(
          Utilities.base64Decode(op.base64),
          op.mime || 'image/png',
          op.object_id + '.png'
        );
        // Preserves objectId and every reviewer comment anchored to this image.
        imgEl.asImage().replace(blob);
        applied++;
      }
    } else if (op.op === 'update-table-cell') {
      var tblEl = slide.getPageElementById(op.object_id);
      if (tblEl && tblEl.getPageElementType() === SlidesApp.PageElementType.TABLE) {
        tblEl.asTable().getCell(op.row, op.col).getText().setText(op.text);
        applied++;
      }
    }
  }
  return 'Applied ' + applied + ' Object-ID slide patch op(s) with comments intact.';
}
