# Conversion

## Engines and licenses

| Engine | Used for | License | How it runs |
|---|---|---|---|
| LibreOffice 26.2 | DOCX, XLSX, PPTX to PDF | MPL-2.0 | Child process |
| PDFium (chromium/8206) | Rendering pages; reading text, lines, and images | BSD-3-Clause and Apache-2.0 | Library loaded in a child process |
| qpdf 12.4 | Reading, flattening rotation, and verifying PDFs | Apache-2.0 | Child process |

| Crate | Version | Used for | License |
|---|---|---|---|
| pdfium-render | 0.9.7 | PDFium bindings | MIT or Apache-2.0 |
| rust_xlsxwriter | 0.105.0 | Writing XLSX | MIT or Apache-2.0 |
| zip, quick-xml | 9.9.0, 0.42.0 | Writing and checking DOCX and PPTX | MIT |
| lopdf | 0.48 | Building a PDF from images | MIT |
| image | 0.25 | Decoding and encoding JPG and PNG | MIT or Apache-2.0 |

The engines are installed separately and are not part of this repository. A distributed image must include their license files; PDFium ships its own in `LICENSE` and `licenses/`.

## Isolation

- Every document is opened in a child process, with arguments passed as an array and never through a shell.
- The child gets an empty environment, a time limit, a memory limit, and a disk limit. Cancelling a job kills it. A crash in an engine fails that one job and leaves the worker running.
- LibreOffice gets a new profile for each document, with macros, active content, and external links disabled. The profile is deleted afterwards.
- Memory is limited by the container, not per process. There is no memory limit when the worker runs directly on Windows.
- Results are opened again before they can be downloaded. PDFs are checked with qpdf, images are decoded, and every part of an Office file is read.

## What each conversion does

| Direction | Result | Known limits |
|---|---|---|
| DOCX, XLSX, PPTX to PDF | Layout produced by LibreOffice | Fonts missing on the server are substituted, so line and page breaks can move. Animations, audio, and video are dropped. Linked pictures are not loaded. |
| PDF to DOCX | Headings, paragraphs, tables, and pictures as editable elements | See below |
| PDF to XLSX | One sheet per page that contains a table | Text outside tables is left out. Formulas cannot be recovered because a PDF only stores their results. |
| PDF to PPTX | One slide per page with text boxes, tables, pictures, and filled rectangles | Charts and complex vector shapes are dropped |
| JPG, PNG to PDF | One page per image, in the chosen order | Baseline and progressive JPEG data is embedded unchanged unless it has to be rotated or converted from CMYK |
| PDF to JPG, PNG | 72 to 300 dpi, all pages or selected ones | 50 megapixels per page, 500 pages per run. The result is a picture, not an editable Office document. |

### Limits of rebuilding Office files from PDF

A PDF stores positions of characters and lines, not paragraphs or tables. The structure is inferred, so the result is editable but **not identical to the original**.

- Tables with ruled lines are detected from those lines, including merged cells. Tables without lines are inferred from aligned columns and can be missed or split incorrectly.
- Two-column pages become a single column in reading order. More complex layouts can end up out of order.
- Pictures and lines inside form XObjects are not read. Their text is.
- Vector drawings, equations, footnotes, headers, footers, and form fields are not rebuilt as such.
- Fonts are referenced by name and not embedded. Word and PowerPoint substitute the ones that are missing.
- White or very light text becomes black in Word, because the coloured background behind it is not carried over.
- Numbers that can be read in two ways, such as `1.200`, stay as text unless the number style is chosen. Numbers with leading zeros or more than 15 digits also stay as text.
- A document without any text is refused with `NEEDS_OCR`. In a mixed document, scanned pages are kept as pictures in Word and PowerPoint, and skipped in Excel.

## Errors

| Code | Meaning |
|---|---|
| `PASSWORD_PROTECTED` | The PDF or Office file is encrypted. Office files are refused at upload. |
| `CORRUPT_FILE` | The engine could not open the file |
| `NEEDS_OCR` | The PDF has no text to rebuild |
| `NO_TABLES` | No table was found for Excel |
| `IMAGE_TOO_LARGE` | An image or rendered page exceeds the pixel limit |
| `PAGE_OUT_OF_RANGE`, `TOO_MANY_PAGES`, `TOO_MANY_OUTPUTS`, `OUTPUT_TOO_LARGE` | A limit was reached |
| `PROCESSING_TIMEOUT` | The job ran longer than `PROCESS_TIMEOUT_SECS` |
| `PROCESSING_FAILED` | The engine stopped or its result did not pass verification |

## Tests

`backend/crates/worker/tests/processing.rs` runs every direction with the real engines. DOCX, XLSX, and PPTX files rebuilt from PDF are opened again with LibreOffice. The fixtures in `tests/fixtures` were made for this project and contain no real data. Results have not been checked in Microsoft Office.
