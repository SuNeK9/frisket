#!/usr/bin/env node
// Node/V8 mock-API verification harness for Frisket Apps Script v2 (`#34`).
// Exercises `docs-sidebar.gs` and `slides-sidebar.gs` against faithful mocks of
// Google Docs/Slides Advanced Services, DocumentApp/SlidesApp, CacheService, and Utilities.

import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const docsGs = require('./docs-sidebar.gs');
const slidesGs = require('./slides-sidebar.gs');

const SHA_A = 'a'.repeat(64);
const SHA_B = 'b'.repeat(64);

function makeCache() {
  const store = new Map();
  return {
    getDocumentCache: () => ({
      put: (k, v) => store.set(k, v),
      get: (k) => (store.has(k) ? store.get(k) : null),
      remove: (k) => store.delete(k),
      _size: () => store.size,
    }),
    _store: store,
  };
}

function makeUtilities() {
  return {
    base64Decode: (b64) => Buffer.from(b64, 'base64'),
    newBlob: (bytes, mime, name) => ({ bytes, mime, name }),
  };
}

const DOC_EL = { PARAGRAPH: 'PARAGRAPH', TABLE: 'TABLE', INLINE_IMAGE: 'INLINE_IMAGE' };

function makeInlineImage(altTitle) {
  let width = 0, height = 0, title = altTitle || '', desc = '', removed = false;
  return {
    getType: () => DOC_EL.INLINE_IMAGE,
    asInlineImage() { return this; },
    getAltTitle: () => title,
    setAltTitle: (t) => { title = t; },
    setAltDescription: (d) => { desc = d; },
    setWidth: (w) => { width = w; },
    setHeight: (h) => { height = h; },
    removeFromParent: () => { removed = true; },
    _state: () => ({ width, height, title, desc, removed }),
  };
}

function makeParagraph(initialImages = []) {
  const children = [...initialImages];
  return {
    getType: () => DOC_EL.PARAGRAPH,
    asParagraph() { return this; },
    getNumChildren: () => children.length,
    getChild: (i) => children[i],
    insertInlineImage: (idx, blob) => {
      const img = makeInlineImage('');
      img._blob = blob;
      children.splice(idx, 0, img);
      return img;
    },
    _children: children,
  };
}

function makeTable(rows, cols) {
  const grid = Array.from({ length: rows }, () =>
    Array.from({ length: cols }, () => {
      const p = makeParagraph();
      return {
        getNumChildren: () => 1,
        getChild: (i) => (i === 0 ? p : undefined),
        _para: p,
      };
    })
  );
  return {
    getType: () => DOC_EL.TABLE,
    asTable() { return this; },
    getNumRows: () => grid.length,
    getRow: (r) => ({ getNumCells: () => grid[r].length }),
    getCell: (r, c) => grid[r][c],
    _grid: grid,
  };
}

function makeBody(children) {
  return {
    getNumChildren: () => children.length,
    getChild: (i) => children[i],
    _children: children,
  };
}

function makeDocsEnv({ hasDocsService = true, rev = 'rev-10', hasSuggestions = false } = {}) {
  const bodyTab1 = makeBody([makeParagraph(), makeTable(2, 2), makeParagraph()]);
  const bodyTab2 = makeBody([makeParagraph([makeInlineImage(`frisket:fig:arch.toml:sha256:${SHA_A}`)])]);
  const tabsById = { 't.0': bodyTab1, 't.1': bodyTab2 };
  const batchCalls = [];
  let currentRev = rev;
  let insertedTable = false;

  const rawDoc = () => {
    const tab1Content = [
      { startIndex: 0, endIndex: 1, sectionBreak: {} },
      {
        startIndex: 1,
        endIndex: 13,
        paragraph: {
          paragraphStyle: { namedStyleType: 'HEADING_1' },
          elements: [{
            startIndex: 1,
            endIndex: 13,
            textRun: {
              content: 'Hello World\n',
              suggestedInsertionIds: hasSuggestions ? ['sug-1'] : [],
            },
          }],
        },
      },
      {
        startIndex: 13,
        endIndex: 25,
        table: {
          tableRows: [
            { tableCells: [{ startIndex: 15, endIndex: 19, content: [{ startIndex: 16, endIndex: 18, paragraph: { elements: [{ textRun: { content: 'H\n' } }] } }] }] },
          ],
        },
      },
    ];
    if (insertedTable) {
      tab1Content.push({
        startIndex: 26,
        endIndex: 60,
        table: {
          tableRows: [
            {
              tableCells: [
                { startIndex: 28, endIndex: 32, content: [{ startIndex: 29, endIndex: 30, paragraph: { elements: [{ textRun: { content: '\n' } }] } }] },
                { startIndex: 33, endIndex: 37, content: [{ startIndex: 34, endIndex: 35, paragraph: { elements: [{ textRun: { content: '\n' } }] } }] },
              ],
            },
            {
              tableCells: [
                { startIndex: 39, endIndex: 43, content: [{ startIndex: 40, endIndex: 41, paragraph: { elements: [{ textRun: { content: '\n' } }] } }] },
                { startIndex: 44, endIndex: 48, content: [{ startIndex: 45, endIndex: 46, paragraph: { elements: [{ textRun: { content: '\n' } }] } }] },
              ],
            },
          ],
        },
      });
    }
    return {
      revisionId: currentRev,
      tabs: [
        {
          tabProperties: { tabId: 't.0', title: 'Main' },
          documentTab: { body: { content: tab1Content }, inlineObjects: {} },
          childTabs: [
            {
              tabProperties: { tabId: 't.1', title: 'Appendix' },
              documentTab: {
                body: {
                  content: [
                    { startIndex: 0, endIndex: 1, sectionBreak: {} },
                    {
                      startIndex: 1,
                      endIndex: 8,
                      paragraph: {
                        elements: [
                          { startIndex: 1, endIndex: 2, inlineObjectElement: { inlineObjectId: 'kix.img1' } },
                          { startIndex: 2, endIndex: 8, textRun: { content: 'Notes\n' } },
                        ],
                      },
                    },
                  ],
                },
                inlineObjects: {
                  'kix.img1': {
                    inlineObjectProperties: {
                      embeddedObject: { title: `frisket:fig:arch.toml:sha256:${SHA_A}` },
                    },
                  },
                },
              },
            },
          ],
        },
      ],
    };
  };

  const env = {
    Docs: hasDocsService
      ? {
          Documents: {
            get: () => rawDoc(),
            batchUpdate: (payload, docId) => {
              batchCalls.push({ docId, payload });
              if (payload.requests.some((r) => r.insertTable)) insertedTable = true;
              currentRev = `rev-${10 + batchCalls.length}`;
              return { writeControl: { requiredRevisionId: currentRev } };
            },
          },
        }
      : undefined,
    DocumentApp: {
      ElementType: DOC_EL,
      getActiveDocument: () => ({
        getId: () => 'doc-42',
        getActiveTab: () => ({ getId: () => 't.0' }),
        getBody: () => bodyTab1,
        getTab: (tid) => (tabsById[tid] ? { asDocumentTab: () => ({ getBody: () => tabsById[tid] }) } : null),
      }),
    },
    CacheService: makeCache(),
    Utilities: makeUtilities(),
    _batchCalls: batchCalls,
    _bodyTab1: bodyTab1,
    _bodyTab2: bodyTab2,
  };
  return env;
}

// ── Test 1: Docs exportFrisketBaseline (multi-tab, SHA-256, suggestions) ────────────────────────
{
  const env = makeDocsEnv({ hasSuggestions: true });
  const snapMain = JSON.parse(docsGs.exportFrisketBaseline(null, env));
  assert.equal(snapMain.schema, 'frisket.snapshot/v2');
  assert.equal(snapMain.document_id, 'doc-42');
  assert.equal(snapMain.revision_id, 'rev-10');
  assert.equal(snapMain.tab_id, 't.0');
  assert.equal(snapMain.available_tabs.length, 2);
  assert.equal(snapMain.available_tabs[1].parent_tab_id, 't.0');
  assert.equal(snapMain.has_suggestions, true);
  assert.equal(snapMain.blocks[0].kind, 'paragraph');
  assert.equal(snapMain.blocks[0].start_index, 1);
  assert.equal(snapMain.blocks[1].kind, 'table');

  const snapApp = JSON.parse(docsGs.exportFrisketBaseline('Appendix', env));
  assert.equal(snapApp.tab_id, 't.1');
  assert.equal(snapApp.blocks[0].inline_images[0].frisket_key, 'arch.toml');
  assert.equal(snapApp.blocks[0].inline_images[0].blob_sha256, SHA_A);
}

// ── Test 2: Docs preflight rejects missing service, stale rev, missing tab, bad/non-para slots ──
{
  const noSvc = makeDocsEnv({ hasDocsService: false });
  const r0 = JSON.parse(docsGs.preflightFrisketPatch(JSON.stringify({ schema: 'frisket.patch/v2' }), noSvc));
  assert.equal(r0.ok, false);
  assert.match(r0.errors[0], /Docs Advanced Service is not enabled/);

  const env = makeDocsEnv({ rev: 'rev-10' });
  const bad = JSON.parse(
    docsGs.preflightFrisketPatch(
      JSON.stringify({
        schema: 'frisket.patch/v2',
        document_id: 'doc-42',
        base_revision_id: 'rev-OLD',
        tab_id: 't.0',
        text_ops: [],
        image_ops: [
          { frisket_key: 'a', blob_sha256: SHA_A, width_pt: 200, height_pt: 100, alt_title: '', alt_desc: '', slot: { slot_kind: 'body-paragraph', child_index: 99, replace_existing: false } },
          { frisket_key: 'b', blob_sha256: SHA_A, width_pt: 200, height_pt: 100, alt_title: '', alt_desc: '', slot: { slot_kind: 'body-paragraph', child_index: 1, replace_existing: false } },
        ],
      }),
      env
    )
  );
  assert.equal(bad.ok, false);
  assert.ok(bad.errors.some((e) => e.includes('Stale revisionId')));
  assert.ok(bad.errors.some((e) => e.includes('clamping forbidden')));
  assert.ok(bad.errors.some((e) => e.includes('not PARAGRAPH')));
  assert.equal(env._batchCalls.length, 0);
}

// ── Test 3: Docs Phase 1A + 1B (tabId, full-mask style, two-sub-batch new table) ────────────────
{
  const env = makeDocsEnv({ rev: 'rev-10' });
  const bundle = {
    schema: 'frisket.patch/v2',
    document_id: 'doc-42',
    base_revision_id: 'rev-10',
    tab_id: 't.0',
    strict: true,
    text_ops: [
      { op: 'insert-text', index: 1, text: 'Title\n' },
      {
        op: 'style-text',
        start: 1,
        end: 6,
        style: { font_family: 'Plus Jakarta Sans', font_weight: 700, font_size_pt_x10: 200, bold: true, italic: false, underline: false, fg_hex: '#111827', bg_hex: null, link_url: null },
      },
      {
        op: 'insert-new-table',
        spec: {
          insert_index: 7,
          table_ordinal: 1,
          rows: 2,
          cols: 2,
          col_widths_pt: [180, 288],
          borderless: false,
          accent_left_hex: null,
          cells: [
            { row: 0, col: 0, text: 'Stage', bg_hex: '#F3F4F6', pad_pt: 6, para_style: { named_style: 'NORMAL_TEXT', alignment: 'START', space_above_pt_x10: 0, space_below_pt_x10: 0, line_spacing_pct: 115, keep_with_next: false, keep_lines_together: false, indent_start_pt_x10: 0, border_bottom_hex: null, shading_hex: null }, runs: [{ start_offset: 0, end_offset: 5, style: { font_family: 'Inter', font_weight: 700, font_size_pt_x10: 100, bold: true, italic: false, underline: false, fg_hex: '#111827', bg_hex: null, link_url: null } }] },
            { row: 1, col: 1, text: '40 ms', bg_hex: null, pad_pt: 6, para_style: { named_style: 'NORMAL_TEXT', alignment: 'END', space_above_pt_x10: 0, space_below_pt_x10: 0, line_spacing_pct: 115, keep_with_next: false, keep_lines_together: false, indent_start_pt_x10: 0, border_bottom_hex: null, shading_hex: null }, runs: [] },
          ],
        },
      },
    ],
    image_ops: [],
  };
  const receipt = JSON.parse(docsGs.applyFrisketStructureAndText(JSON.stringify(bundle), env));
  assert.equal(receipt.ok, true);
  assert.equal(receipt.old_revision_id, 'rev-10');
  assert.equal(receipt.new_revision_id, 'rev-12');
  assert.equal(env._batchCalls.length, 2, 'must execute 1A and 1B sub-batches');
  assert.equal(env._batchCalls[0].payload.writeControl.requiredRevisionId, 'rev-10');
  assert.equal(env._batchCalls[1].payload.writeControl.requiredRevisionId, 'rev-11');
  // Every request in 1A carries tabId = 't.0'
  assert.equal(env._batchCalls[0].payload.requests[0].insertText.location.tabId, 't.0');
  const tsReq = env._batchCalls[0].payload.requests[1].updateTextStyle;
  assert.equal(tsReq.range.tabId, 't.0');
  assert.ok(tsReq.fields.includes('backgroundColor'), 'full-mask must reset backgroundColor');
  // Sub-batch 1B populates descending cell (1,1) at index 45 before (0,0) at index 29!
  const inserts1B = env._batchCalls[1].payload.requests.filter((r) => r.insertText);
  assert.equal(inserts1B[0].insertText.location.index, 45);
  assert.equal(inserts1B[1].insertText.location.index, 29);
}

// ── Test 4: Docs Phase 2 chunked upload, explicit pt sizing, TableCell slot, & idempotency ──────
{
  const env = makeDocsEnv();
  const payload = Buffer.from('fake-3x-png-payload-bytes').toString('base64');
  const half = Math.floor(payload.length / 2);
  docsGs.uploadFrisketBlobChunk('fig_0', 0, payload.slice(0, half), env);
  docsGs.uploadFrisketBlobChunk('fig_0', 1, payload.slice(half), env);

  const cellOp = {
    frisket_key: 'panel.toml',
    blob_sha256: SHA_B,
    width_pt: 220,
    height_pt: 132,
    alt_title: `frisket:fig:panel.toml:sha256:${SHA_B}`,
    alt_desc: 'Panel A',
    slot: { slot_kind: 'table-cell-paragraph', table_child_index: 1, row: 0, col: 1, cell_child_index: 0, replace_existing: true },
  };
  const r1 = JSON.parse(docsGs.applyFrisketStagedImageOp('t.0', JSON.stringify(cellOp), 'fig_0', 2, env));
  assert.equal(r1.ok, true);
  assert.equal(r1.idempotent_skip, false);
  assert.equal(env.CacheService._store.size, 0, 'staging cache must be cleaned up');
  const cellPara = env._bodyTab1._children[1]._grid[0][1]._para;
  assert.equal(cellPara._children.length, 1);
  assert.equal(cellPara._children[0]._state().width, 220);
  assert.equal(cellPara._children[0]._state().height, 132);
  assert.equal(cellPara._children[0]._state().title, cellOp.alt_title);

  // Crash-retry idempotency: applying the same op again skips without duplicating!
  const r2 = JSON.parse(docsGs.applyFrisketImageOp('t.0', JSON.stringify(cellOp), payload, env));
  assert.equal(r2.idempotent_skip, true);
  assert.equal(cellPara._children.length, 1);

  // Non-clamping refusal when targeting a TABLE child as a BodyParagraph
  assert.throws(
    () =>
      docsGs.applyFrisketImageOp(
        't.0',
        JSON.stringify({ ...cellOp, slot: { slot_kind: 'body-paragraph', child_index: 1, replace_existing: false } }),
        payload,
        env
      ),
    /expected PARAGRAPH/
  );
}

// ── Slides Mock Environment ────────────────────────────────────────────────────────────────────
const SLIDE_EL = { SHAPE: 'SHAPE', IMAGE: 'IMAGE', TABLE: 'TABLE' };

function makeSlidesEnv({ hasSlidesService = true, rev = 'srev-5' } = {}) {
  let shapeText = 'Old Headline';
  const styledRuns = [];
  let cellText = '100ms';
  let notesText = 'Old notes';
  let imgTitle = `frisket:el:s1_fig:sha256:${SHA_A}`;
  let imgReplacedCount = 0;

  const makeTextRange = (getter, setter) => ({
    setText: (t) => setter(t),
    getRange: (s, e) => ({
      getTextStyle: () => {
        const rec = { s, e };
        styledRuns.push(rec);
        return {
          setFontFamily: (f) => { rec.font = f; },
          setFontSize: (sz) => { rec.size = sz; },
          setBold: (b) => { rec.bold = b; },
          setItalic: (it) => { rec.italic = it; },
          setForegroundColor: (c) => { rec.fg = c; },
        };
      },
    }),
    _get: getter,
  });

  const elements = {
    'g_title_1': {
      getPageElementType: () => SLIDE_EL.SHAPE,
      asShape: () => ({ getText: () => makeTextRange(() => shapeText, (v) => { shapeText = v; }) }),
    },
    'g_tbl_1': {
      getPageElementType: () => SLIDE_EL.TABLE,
      asTable: () => ({
        getNumRows: () => 2,
        getRow: () => ({ getNumCells: () => 2 }),
        getCell: () => ({ getText: () => makeTextRange(() => cellText, (v) => { cellText = v; }) }),
      }),
    },
    'g_img_1': {
      getPageElementType: () => SLIDE_EL.IMAGE,
      asImage: () => ({
        getTitle: () => imgTitle,
        setTitle: (t) => { imgTitle = t; },
        setDescription: () => {},
        replace: () => { imgReplacedCount++; },
      }),
    },
  };

  const slide1 = {
    getObjectId: () => 'g_slide_1',
    getPageElementById: (id) => elements[id] || null,
    getNotesPage: () => ({
      getSpeakerNotesShape: () => ({
        getText: () => ({ setText: (t) => { notesText = t; } }),
      }),
    }),
  };

  return {
    Slides: hasSlidesService
      ? {
          Presentations: {
            get: () => ({
              revisionId: rev,
              slides: [
                {
                  objectId: 'g_slide_1',
                  pageElements: [
                    { objectId: 'g_title_1', title: 'frisket:el:s1_title', shape: { text: { textElements: [{ textRun: { content: shapeText + '\n' } }] } } },
                    { objectId: 'g_img_1', title: imgTitle, image: {} },
                    {
                      objectId: 'g_tbl_1',
                      title: 'frisket:el:s1_tbl',
                      table: { tableRows: [{ tableCells: [{ text: { textElements: [{ textRun: { content: 'A\n' } }] } }, { text: { textElements: [{ textRun: { content: 'B\n' } }] } }] }] },
                    },
                  ],
                },
              ],
            }),
          },
        }
      : undefined,
    SlidesApp: {
      PageElementType: SLIDE_EL,
      getActivePresentation: () => ({
        getId: () => 'pres-7',
        getSlides: () => [slide1],
      }),
    },
    CacheService: makeCache(),
    Utilities: makeUtilities(),
    _state: () => ({ shapeText, styledRuns, cellText, notesText, imgTitle, imgReplacedCount }),
  };
}

// ── Test 5: Slides baseline export, strict preflight (zero silent skips), rich apply & replace ──
{
  const env = makeSlidesEnv();
  const snap = JSON.parse(slidesGs.exportFrisketSlideBaseline(env));
  assert.equal(snap.schema, 'frisket.slide-snapshot/v2');
  assert.equal(snap.revision_id, 'srev-5');
  assert.equal(snap.elements[0].frisket_key, 's1_title');
  assert.equal(snap.elements[1].frisket_key, 's1_fig');
  assert.equal(snap.elements[1].blob_sha256, SHA_A);

  // Strict preflight aborts on missing object_id / bad table bounds with zero mutations!
  const badPatch = {
    schema: 'frisket.slide-patch/v2',
    presentation_id: 'pres-7',
    base_revision_id: 'srev-5',
    strict: true,
    v2_ops: [
      { op: 'update-shape-rich-text', slide_id: 'g_slide_1', object_id: 'g_MISSING', text: 'Nope', runs: [] },
      { op: 'update-table-cell-rich-text', slide_id: 'g_slide_1', object_id: 'g_tbl_1', row: 9, col: 0, text: 'OOB', runs: [] },
    ],
    image_ops: [],
  };
  const abortReceipt = JSON.parse(slidesGs.applyFrisketSlideTextOps(JSON.stringify(badPatch), env));
  assert.equal(abortReceipt.ok, false);
  assert.equal(abortReceipt.applied_ops, 0);
  assert.equal(abortReceipt.skipped.length, 2);
  assert.equal(env._state().shapeText, 'Old Headline', 'strict abort must perform zero mutations');

  // Stale revisionId fails loudly
  const stale = JSON.parse(
    slidesGs.preflightFrisketSlidePatch(
      JSON.stringify({ schema: 'frisket.slide-patch/v2', presentation_id: 'pres-7', base_revision_id: 'srev-OLD', v2_ops: [] }),
      env
    )
  );
  assert.equal(stale.ok, false);
  assert.ok(stale.errors.some((e) => e.includes('Stale revisionId')));

  // Valid rich apply + chunked image replace + idempotent retry
  const goodPatch = {
    schema: 'frisket.slide-patch/v2',
    presentation_id: 'pres-7',
    base_revision_id: 'srev-5',
    strict: true,
    v2_ops: [
      {
        op: 'update-shape-rich-text',
        slide_id: 'g_slide_1',
        object_id: 'g_title_1',
        text: 'New Headline',
        runs: [{ start: 0, end: 12, font_family: 'Plus Jakarta Sans', font_size_pt_x10: 240, bold: true, italic: false, fg_hex: '#111827' }],
      },
      { op: 'update-table-cell-rich-text', slide_id: 'g_slide_1', object_id: 'g_tbl_1', row: 0, col: 1, text: '40ms', runs: [] },
      { op: 'update-notes', slide_id: 'g_slide_1', notes: 'Updated speaker notes' },
    ],
    image_ops: [],
  };
  const okReceipt = JSON.parse(slidesGs.applyFrisketSlideTextOps(JSON.stringify(goodPatch), env));
  assert.equal(okReceipt.ok, true);
  assert.equal(okReceipt.applied_ops, 3);
  assert.equal(okReceipt.skipped.length, 0);
  assert.equal(env._state().shapeText, 'New Headline');
  assert.equal(env._state().styledRuns[0].font, 'Plus Jakarta Sans');
  assert.equal(env._state().cellText, '40ms');
  assert.equal(env._state().notesText, 'Updated speaker notes');

  const imgB64 = Buffer.from('updated-slide-png').toString('base64');
  slidesGs.uploadFrisketSlideBlobChunk('sl_0', 0, imgB64, env);
  const imgOp = {
    slide_id: 'g_slide_1',
    object_id: 'g_img_1',
    frisket_key: 's1_fig',
    blob_sha256: SHA_B,
    alt_title: `frisket:el:s1_fig:sha256:${SHA_B}`,
    alt_desc: 'Arch',
    unchanged: false,
  };
  const ir1 = JSON.parse(slidesGs.applyFrisketSlideStagedImageOp(JSON.stringify(imgOp), 'sl_0', 1, env));
  assert.equal(ir1.ok, true);
  assert.equal(ir1.idempotent_skip, false);
  assert.equal(env._state().imgReplacedCount, 1);

  // Retry with same SHA-256 skips idempotently
  const ir2 = JSON.parse(slidesGs.applyFrisketSlideImageOp(JSON.stringify(imgOp), imgB64, env));
  assert.equal(ir2.idempotent_skip, true);
  assert.equal(env._state().imgReplacedCount, 1);
}

console.log('APPS_SCRIPT_V2_V8_HARNESS OK (all Docs & Slides v2 invariants verified)');
