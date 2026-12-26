# Editor and OCR

## PDF editor

The editor adds content on top of a page. It does not retype the original text, because a PDF stores positioned glyphs rather than paragraphs. To replace text, cover it with a box and write new text on top.

Available: text, images, signatures (drawn or uploaded), highlight, underline, strikethrough, freehand drawing, cover boxes, crop, watermark, page numbers, page rotation, page deletion, undo, and redo.

### Coordinates

Every object is stored in points, with zero at the top left of the page **as a reader sees it**: after the document's own crop box and `/Rotate`, but before any rotation added in the editor. The browser and the server use the same space, so zoom and rotation in the preview do not affect the exported position. `backend/crates/worker/src/child/stamp.rs` converts it to PDF coordinates.

Text uses the Liberation fonts in `backend/crates/core/fonts`. The browser downloads the same files from `GET /api/fonts/{id}`, with kerning and ligatures turned off, so text has the same width in the preview and in the PDF. Only the glyphs that are used are embedded, and the added text stays searchable.

### Request

```json
{
  "tool": "edit",
  "pages": [
    {
      "page": 1,
      "rotate": 90,
      "crop": { "x": 20, "y": 20, "width": 500, "height": 700 },
      "objects": [
        { "type": "text", "x": 50, "y": 60, "angle": 0, "text": "Approved", "size": 16, "font": "sans", "bold": true, "color": "#111a36", "opacity": 1 },
        { "type": "image", "x": 50, "y": 100, "angle": 0, "width": 120, "height": 40, "file_id": "…" },
        { "type": "rect", "x": 50, "y": 200, "width": 200, "height": 14, "color": "#ffe14d", "multiply": true },
        { "type": "ink", "strokes": [[[50, 300], [80, 320]]], "width": 2, "color": "#1d3fbf" }
      ]
    }
  ]
}
```

Pages that are left out are deleted. Highlights, underlines, strikethroughs, and cover boxes are all `rect` objects; watermarks and page numbers are `text` objects. Images are uploaded first with `POST /api/jobs/{id}/images` (JPG or PNG, up to 50 per job).

The edits are written to the job workspace, not to the database, and expire together with the other files.

### Sign, watermark, and page numbers

These three tools use the same engine and the same `pages` payload, with `sign`, `watermark`, or `page-numbers` as the tool. Only the page in the browser and the name of the result differ.

- **Sign** opens the editor with only the signature and text tools. A signature can be copied to all pages. Pictures are accepted for `edit` and `sign` jobs only.
- **Watermark** and **page numbers** show a form with a live preview. The first page can be skipped when numbering, for documents with a cover; the next page then gets the first number.
- A watermark is ordinary page content. It labels a document but does not protect it.

### Limits

- **Cover boxes and cropping only hide content.** It can still be extracted from the file, so neither is a way to remove confidential data.
- Signatures are pictures, not certified digital signatures. Editing a digitally signed PDF invalidates its signature.
- The fonts cover Latin, Greek, and Cyrillic. Text with other characters, including CJK, emoji, and right-to-left scripts, is refused instead of being exported as empty boxes.
- On pages that receive objects, form fields and comments become a fixed part of the page. Otherwise readers would draw them over the new objects. The exception is a filled field whose stored appearance is empty: it stays a live field so its value is not lost, and it is drawn above the new objects.
- Unsaved edits exist only in the open web page and are lost when it is closed or reloaded.

## OCR

Scanned PDFs, JPGs, and PNGs become a PDF that looks the same but has an invisible text layer, plus a TXT file.

For each page the worker:

1. Keeps the page as it is when it already has text. A scan with only a little text, such as a scanner app's footer, is still read.
2. Renders the page in grayscale at 300 dpi, or less for very large pages.
3. Skips the page when it is blank.
4. Measures the tilt, up to 15 degrees, and straightens a copy. Tesseract alone returns almost nothing for a page tilted by 8 degrees.
5. Runs Tesseract, which also detects pages turned by 90, 180, or 270 degrees.
6. Turns the recognized text back to the original tilt and places it over the untouched page.

The job reports its progress while it runs. Afterwards `job.report` contains the average confidence and lists the pages that were hard to read, blank, already had text, or were straightened. Confidence is Tesseract's own estimate, not a measured accuracy.

| Situation | Result |
|---|---|
| Every page already has text | `ALREADY_HAS_TEXT` |
| No text on any page | `NO_TEXT_FOUND` |
| Language not installed | `LANGUAGE_UNAVAILABLE` |
| More pages than `OCR_MAX_PAGES` | `TOO_MANY_PAGES` |

### Languages

Request: `{"tool":"ocr","languages":["ind","eng"]}`, with one to three languages. The worker reports the `*.traineddata` files it finds in `TESSDATA_PATH`, and `GET /api/tools` lists them in `limits.ocr_languages`. To add a language, copy its file from [tessdata_fast](https://github.com/tesseract-ocr/tessdata_fast) into that folder. No restart is needed.

The `fast` models are used because they were as accurate as the `best` models on clean test pages and took less than half the time.

### Limits

- Very noisy scans, dark photos, and handwriting are often misread or not read at all.
- Photos taken at an angle are not corrected for perspective.
- Tables and columns are read as text; their layout is not kept in the TXT file.

## Licenses

| Component | License |
|---|---|
| Tesseract and tessdata_fast | Apache-2.0 |
| Liberation Fonts 2.1.5 | SIL Open Font License 1.1, see `backend/crates/core/fonts/LICENSE` |
| ttf-parser, subsetter | MIT/Apache-2.0 |
