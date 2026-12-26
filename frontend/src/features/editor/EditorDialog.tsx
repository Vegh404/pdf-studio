import {
  ChevronLeft,
  ChevronRight,
  Crop,
  Droplets,
  Eraser,
  Hash,
  Highlighter,
  ImagePlus,
  Maximize,
  MousePointer2,
  Pencil,
  Redo2,
  RotateCcw,
  RotateCw,
  Signature,
  Strikethrough,
  Trash2,
  Type,
  Underline,
  Undo2,
  X,
  ZoomIn,
  ZoomOut,
  type LucideIcon,
} from 'lucide-react';
import { memo, useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { errorMessage } from '../../lib/api';
import { useText, type Dictionary, type Message } from '../../lib/i18n';
import type { PdfDocument } from '../pdf/pdf';
import { formatSize } from '../upload/files';
import {
  add,
  centerOf,
  clampArea,
  originFor,
  quarter,
  turn,
  turnedSize,
  type Area,
  type Point,
} from './geometry';
import {
  Color,
  GRID,
  ItemFields,
  NumberField,
  NumberingFields,
  WatermarkFields,
} from './Inspector';
import { markArea, readRuns, runsWithin, type TextRun } from './marks';
import {
  cleanText,
  NEW_NUMBERING,
  NEW_WATERMARK,
  uprightAngle,
  placeOn,
  visibleArea,
  type ImageItem,
  type Item,
  type MarkKind,
  type Sheet,
  type TextItem,
} from './model';
import { SheetPreview, type SheetPreviewProps } from './SheetPreview';
import { SignatureDialog } from './SignatureDialog';
import { Stage, type Gesture } from './Stage';
import type { Editor, EditorMode } from './useEditor';

const TOOLS = {
  select: MousePointer2,
  text: Type,
  image: ImagePlus,
  signature: Signature,
  ink: Pencil,
  highlight: Highlighter,
  underline: Underline,
  strike: Strikethrough,
  cover: Eraser,
  crop: Crop,
  watermark: Droplets,
  numbers: Hash,
} satisfies Record<string, LucideIcon>;
export type EditorTool = keyof typeof TOOLS;

const MODES: Record<EditorMode, EditorTool[]> = {
  edit: Object.keys(TOOLS) as EditorTool[],
  sign: ['select', 'signature', 'text'],
};

const GESTURES: Partial<Record<EditorTool, Gesture>> = {
  text: 'point',
  ink: 'ink',
  highlight: 'area',
  underline: 'area',
  strike: 'area',
  cover: 'area',
  crop: 'area',
};

const ZOOMS = [1, 1.25, 1.5, 2, 3, 4];
const PICTURES = 'image/png,image/jpeg';
/** Batas server untuk area crop, dalam point. */
const MIN_CROP = 10;

const A4_WIDTH = 595;
const NEW_TEXT_SIZE = 16;
const NEW_TEXT = { font: 'sans', bold: false, color: '#111a36', opacity: 1 } as const;
const NEW_COLORS = {
  highlight: '#ffe14d',
  underline: '#d43a2a',
  strike: '#d43a2a',
  cover: '#ffffff',
  ink: '#1d3fbf',
};

function IconButton(props: {
  label: string;
  disabled?: boolean;
  pressed?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      aria-label={props.label}
      title={props.label}
      aria-pressed={props.pressed}
      disabled={props.disabled}
      onClick={props.onClick}
      className={`grid size-11 shrink-0 cursor-pointer place-items-center rounded-lg disabled:cursor-not-allowed disabled:opacity-40 ${
        props.pressed ? 'bg-brand text-on-brand' : 'text-muted hover:text-ink'
      }`}
    >
      {props.children}
    </button>
  );
}

const THUMB = { width: 72, height: 84 };

/** Dokumen bisa ratusan halaman, jadi hanya halaman yang berubah yang digambar ulang. */
const Thumb = memo(
  function Thumb(props: Omit<SheetPreviewProps, 'width' | 'height'>) {
    return <SheetPreview {...props} {...THUMB} />;
  },
  (a, b) =>
    a.pdf === b.pdf &&
    a.label === b.label &&
    a.index === b.index &&
    a.fonts === b.fonts &&
    a.pictures === b.pictures &&
    a.draft.sheets[a.index] === b.draft.sheets[b.index] &&
    a.draft.watermark === b.draft.watermark &&
    a.draft.numbering === b.draft.numbering &&
    a.draft.sheets.length === b.draft.sheets.length,
);

interface Props {
  mode: EditorMode;
  name: string;
  pdf: PdfDocument;
  editor: Editor;
  maxImageBytes: number;
  saving: boolean;
  error: Message | null;
  onSave: () => void;
  onClose: () => void;
}

export function EditorDialog(props: Props) {
  const { mode, name, pdf, editor, maxImageBytes, saving, error, onSave, onClose } = props;
  const { draft, change, fonts, pictures } = editor;
  const t = useText();
  const dialog = useRef<HTMLDialogElement>(null);
  const stage = useRef<HTMLDivElement>(null);
  const strip = useRef<HTMLOListElement>(null);
  const picker = useRef<HTMLInputElement>(null);
  const [room, setRoom] = useState({ width: 0, height: 0 });
  const [zoom, setZoom] = useState(0);
  const [position, setPosition] = useState(0);
  const [tool, setTool] = useState<EditorTool>('select');
  const [selected, setSelected] = useState<string | null>(null);
  const [colors, setColors] = useState(NEW_COLORS);
  const [penWidth, setPenWidth] = useState(2.5);
  const [signing, setSigning] = useState(false);
  const [signFirst] = useState(mode === 'sign' && !editor.changed);
  const [notice, setNotice] = useState<Message | null>(null);
  const runs = useRef(new Map<number, Promise<TextRun[]>>());

  const count = draft.sheets.length;
  const index = Math.min(position, count - 1);
  const sheet = draft.sheets[index];
  const chosen = sheet?.items.find(({ id }) => id === selected);

  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
    if (!signFirst) return;
    // Dialog kedua harus dibuka setelah editor, supaya tampil di atasnya.
    const frame = requestAnimationFrame(() => setSigning(true));
    return () => cancelAnimationFrame(frame);
  }, [signFirst]);

  useEffect(() => {
    const element = stage.current;
    if (!element) return;
    const observer = new ResizeObserver(() =>
      setRoom({ width: element.clientWidth - 32, height: element.clientHeight - 32 }),
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  if (!sheet) return null;

  const changeSheet = (update: (sheet: Sheet) => Sheet, key: string | null = null) =>
    change(
      (current) => ({
        ...current,
        sheets: current.sheets.map((one) => (one.page === sheet.page ? update(one) : one)),
      }),
      key,
    );
  const addItem = (item: Item) =>
    changeSheet((current) => ({ ...current, items: [...current.items, item] }));
  const changeItem = (item: Item, key: string) =>
    changeSheet(
      (current) => ({
        ...current,
        items: current.items.map((one) => (one.id === item.id ? item : one)),
      }),
      key,
    );
  const removeItem = (id: string) => {
    changeSheet((current) => ({
      ...current,
      items: current.items.filter((one) => one.id !== id),
    }));
    setSelected(null);
  };
  const select = (id: string | null) => {
    setSelected(id);
    // Kotak teks yang ditinggalkan kosong tidak terlihat, jadi tidak ada gunanya disimpan.
    if (chosen?.type === 'text' && chosen.id !== id && !chosen.text.trim()) {
      changeSheet((current) => ({
        ...current,
        items: current.items.filter((one) => one.id !== chosen.id),
      }));
    }
  };
  const pickTool = (next: EditorTool) => {
    select(null);
    setNotice(null);
    if (next === 'image') {
      picker.current?.click();
      setTool('select');
    } else if (next === 'signature') {
      setSigning(true);
      setTool('select');
    } else {
      setTool(next);
    }
  };
  const go = (next: number) => {
    const target = Math.min(Math.max(next, 0), count - 1);
    select(null);
    setPosition(target);
    strip.current?.children[target]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  };

  const addText = (at: Point) => {
    const angle = uprightAngle(sheet);
    // 16 pt di kertas A4, dan sebanding di halaman yang lebih besar.
    const { width } = turnedSize(sheet.size, sheet.rotate);
    const size = Math.max(NEW_TEXT_SIZE, Math.round((width / A4_WIDTH) * NEW_TEXT_SIZE));
    // Ketukan berada di tengah tinggi baris pertama.
    const origin = add(at, turn({ x: 0, y: -size * 0.6 }, angle));
    const item: TextItem = {
      id: crypto.randomUUID(),
      type: 'text',
      ...NEW_TEXT,
      size,
      ...origin,
      angle,
      text: '',
    };
    addItem(item);
    setTool('select');
    setSelected(item.id);
  };

  const addPicture = async (file: File, share: number) => {
    setSigning(false);
    setNotice(null);
    if (!PICTURES.split(',').includes(file.type)) {
      setNotice(() => (text: Dictionary) => text.editor.wrongPicture);
      return;
    }
    if (file.size > maxImageBytes) {
      setNotice(() => (text: Dictionary) => text.upload.tooLarge(formatSize(maxImageBytes, text)));
      return;
    }
    try {
      const { id: asset, ...natural } = await editor.addPicture(file);
      const area = visibleArea(sheet);
      const shown = turnedSize(area, sheet.rotate);
      const scale = Math.min(
        (shown.width * share) / natural.width,
        (shown.height * share) / natural.height,
      );
      const size = { width: natural.width * scale, height: natural.height * scale };
      const angle = uprightAngle(sheet);
      const origin = originFor(centerOf(area), size, angle);
      const id = crypto.randomUUID();
      addItem({ id, type: 'image', asset, ...origin, ...size, angle, opacity: 1 });
      setTool('select');
      setSelected(id);
    } catch (failure) {
      setNotice(() => errorMessage(failure));
    }
  };

  const mark = async (kind: MarkKind, area: Area) => {
    let known = runs.current.get(sheet.page);
    if (!known) {
      // Halaman tanpa lapisan teks yang terbaca tetap bisa ditandai bebas.
      known = readRuns(pdf, sheet.page).catch(() => []);
      runs.current.set(sheet.page, known);
    }
    const found = runsWithin(await known, area);
    const targets = found.length > 0 ? found : [{ area, up: uprightAngle(sheet) }];
    addItem({
      id: crypto.randomUUID(),
      type: 'mark',
      kind,
      areas: targets.map((run) => markArea(kind, run)),
      color: colors[kind],
    });
  };

  const onArea = (area: Area) => {
    if (tool === 'crop') {
      if (Math.min(area.width, area.height) < MIN_CROP) return;
      changeSheet((current) => ({ ...current, crop: area }));
    } else if (tool === 'cover') {
      if (area.width === 0 || area.height === 0) return;
      addItem({ id: crypto.randomUUID(), type: 'cover', ...area, color: colors.cover });
    } else if (tool === 'highlight' || tool === 'underline' || tool === 'strike') {
      void mark(tool, area);
    }
  };

  const cropAll = () =>
    change((current) => ({
      ...current,
      sheets: current.sheets.map((one) => {
        const crop = sheet.crop && clampArea(sheet.crop, one.size);
        return crop && Math.min(crop.width, crop.height) >= MIN_CROP ? { ...one, crop } : one;
      }),
    }));

  /** Salinan lama gambar yang sama diganti, jadi aman ditekan lagi setelah digeser. */
  const copyToAll = (item: ImageItem) =>
    change((current) => ({
      ...current,
      sheets: current.sheets.map((one) => {
        if (one.page === sheet.page) return one;
        const others = one.items.filter(
          (other) => other.type !== 'image' || other.asset !== item.asset,
        );
        return { ...one, items: [...others, placeOn(item, sheet.size, one.size)] };
      }),
    }));

  const rotate = (degrees: number) =>
    changeSheet((current) => ({ ...current, rotate: quarter(current.rotate + degrees) }));
  const removePage = () => {
    setSelected(null);
    change((current) => ({
      ...current,
      sheets: current.sheets.filter(({ page }) => page !== sheet.page),
    }));
  };

  const onKeyDown = (event: KeyboardEvent) => {
    const target = event.target as HTMLElement;
    if (target.matches('input, textarea, select')) return;
    const key = event.key.toLowerCase();
    if (event.ctrlKey || event.metaKey) {
      if (key === 'z') (event.shiftKey ? editor.redo : editor.undo)();
      else if (key === 'y') editor.redo();
      else return;
    } else if ((key === 'delete' || key === 'backspace') && selected) removeItem(selected);
    else if (key === 'escape' && (selected || tool !== 'select')) pickTool('select');
    else if (key === 'pagedown') go(index + 1);
    else if (key === 'pageup') go(index - 1);
    else return;
    event.preventDefault();
  };

  const strong = 'font-bold text-ink';
  const link =
    'min-h-11 cursor-pointer text-left text-sm font-bold text-brand hover:underline disabled:opacity-40';
  const drawing = tool === 'highlight' || tool === 'underline' || tool === 'strike';

  const panel = () => {
    if (chosen) {
      return (
        <>
          <div className="mb-3 flex items-center justify-between gap-2">
            <h3 className={strong}>
              {mode === 'sign' && chosen.type === 'image'
                ? t.editor.tools.signature
                : t.editor.item[chosen.type]}
            </h3>
            <button
              type="button"
              onClick={() => removeItem(chosen.id)}
              className="inline-flex min-h-11 cursor-pointer items-center gap-1.5 text-sm font-bold text-danger hover:underline"
            >
              <Trash2 size={16} aria-hidden />
              {t.editor.removeItem}
            </button>
          </div>
          <ItemFields
            key={chosen.id}
            item={chosen}
            onChange={(item) =>
              changeItem(
                item.type === 'text' ? { ...item, text: cleanText(item.text) } : item,
                `fields-${item.id}`,
              )
            }
          />
          {mode === 'sign' && chosen.type === 'image' && count > 1 && (
            <button type="button" onClick={() => copyToAll(chosen)} className={link}>
              {t.editor.applyAll}
            </button>
          )}
          {chosen.type === 'cover' && <p className="mt-3 text-muted">{t.editor.help.cover}</p>}
        </>
      );
    }
    return (
      <>
        <h3 className={strong}>{t.editor.tools[tool]}</h3>
        <p className="mt-1 mb-3 text-muted">
          {t.editor.help[tool === 'image' || tool === 'signature' ? 'select' : tool]}
        </p>
        {(drawing || tool === 'cover') && (
          <Color
            value={colors[tool]}
            onChange={(color) => setColors({ ...colors, [tool]: color })}
          />
        )}
        {tool === 'ink' && (
          <div className={GRID}>
            <Color value={colors.ink} onChange={(ink) => setColors({ ...colors, ink })} />
            <NumberField
              label={t.editor.fields.width}
              value={penWidth}
              min={0.5}
              max={40}
              onChange={setPenWidth}
            />
          </div>
        )}
        {tool === 'crop' && sheet.crop && (
          <div className="flex flex-wrap gap-x-5">
            {count > 1 && (
              <button type="button" onClick={cropAll} className={link}>
                {t.editor.applyAll}
              </button>
            )}
            <button
              type="button"
              onClick={() => changeSheet((current) => ({ ...current, crop: null }))}
              className={link}
            >
              {t.editor.cropRemove}
            </button>
          </div>
        )}
        {tool === 'watermark' && (
          <WatermarkFields
            value={draft.watermark ?? NEW_WATERMARK}
            onChange={(value) =>
              change(
                (current) => ({ ...current, watermark: { ...value, text: cleanText(value.text) } }),
                'watermark',
              )
            }
          />
        )}
        {tool === 'numbers' && (
          <>
            <button
              type="button"
              aria-pressed={draft.numbering !== null}
              onClick={() =>
                change((current) => ({
                  ...current,
                  numbering: current.numbering ? null : NEW_NUMBERING,
                }))
              }
              className={link}
            >
              {draft.numbering ? t.editor.numbersRemove : t.editor.numbersAdd}
            </button>
            {draft.numbering && (
              <NumberingFields
                value={draft.numbering}
                onChange={(numbering) =>
                  change((current) => ({ ...current, numbering }), 'numbering')
                }
              />
            )}
          </>
        )}
      </>
    );
  };

  const problem =
    editor.unsupported.length > 0
      ? t.editor.unsupported(editor.unsupported.slice(0, 5).join(' '))
      : (notice ?? error)?.(t);

  return (
    <dialog
      ref={dialog}
      aria-label={t.editor.title(name)}
      onClose={(event) => event.target === dialog.current && onClose()}
      onKeyDown={onKeyDown}
      className="m-0 h-dvh max-h-none w-screen max-w-none bg-canvas text-ink"
    >
      <div className="flex h-full flex-col">
        <header className="flex items-center gap-1 border-b border-line bg-surface py-1.5 pr-2 pl-4">
          <h2 className="mr-auto min-w-0 truncate font-bold">{name}</h2>
          <IconButton label={t.editor.undo} disabled={!editor.canUndo} onClick={editor.undo}>
            <Undo2 size={20} aria-hidden />
          </IconButton>
          <IconButton label={t.editor.redo} disabled={!editor.canRedo} onClick={editor.redo}>
            <Redo2 size={20} aria-hidden />
          </IconButton>
          <button
            type="button"
            disabled={!editor.ready || saving}
            onClick={onSave}
            className="mx-1 min-h-11 shrink-0 cursor-pointer rounded-xl bg-brand px-4 font-bold text-on-brand disabled:cursor-not-allowed disabled:opacity-50"
          >
            {saving ? t.editor.saving : t.editor.save}
          </button>
          <IconButton label={t.editor.close} onClick={() => dialog.current?.close()}>
            <X size={20} aria-hidden />
          </IconButton>
        </header>

        <div
          role="toolbar"
          aria-label={t.editor.toolbar}
          className="flex shrink-0 gap-0.5 overflow-x-auto border-b border-line bg-surface px-2 py-1 lg:justify-center"
        >
          {MODES[mode].map((id) => {
            const Icon = TOOLS[id];
            return (
              <IconButton
                key={id}
                label={t.editor.tools[id]}
                pressed={tool === id}
                onClick={() => pickTool(id)}
              >
                <Icon size={20} aria-hidden />
              </IconButton>
            );
          })}
          {mode === 'edit' && (
            <>
              <span aria-hidden className="mx-1 w-px shrink-0 bg-line" />
              <IconButton label={t.editor.rotateLeft} onClick={() => rotate(-90)}>
                <RotateCcw size={20} aria-hidden />
              </IconButton>
              <IconButton label={t.editor.rotateRight} onClick={() => rotate(90)}>
                <RotateCw size={20} aria-hidden />
              </IconButton>
              <IconButton label={t.editor.removePage} disabled={count === 1} onClick={removePage}>
                <Trash2 size={20} aria-hidden />
              </IconButton>
            </>
          )}
        </div>

        {(problem || editor.fontsFailed) && (
          <p role="alert" className="bg-danger/10 px-4 py-2 text-center font-semibold">
            {problem ?? (
              <>
                {t.editor.fontsFailed}{' '}
                <button
                  type="button"
                  onClick={editor.retryFonts}
                  className="cursor-pointer font-bold text-brand underline"
                >
                  {t.tools.retry}
                </button>
              </>
            )}
          </p>
        )}

        <div className="flex min-h-0 flex-1 flex-col lg:flex-row">
          <ol
            ref={strip}
            aria-label={t.viewer.pageList}
            className="flex shrink-0 gap-2 overflow-auto border-line bg-surface p-2 max-lg:order-last max-lg:border-t max-sm:hidden lg:w-32 lg:flex-col lg:border-r"
          >
            {draft.sheets.map(({ page }, at) => (
              <li key={page} className="shrink-0">
                <button
                  type="button"
                  aria-label={t.viewer.openPage(at + 1)}
                  aria-current={at === index ? 'page' : undefined}
                  onClick={() => go(at)}
                  className={`flex cursor-pointer flex-col items-center gap-1 rounded-lg border-2 p-1.5 text-xs font-semibold lg:w-full ${
                    at === index ? 'border-brand bg-brand/10' : 'border-transparent'
                  }`}
                >
                  <Thumb
                    pdf={pdf}
                    draft={draft}
                    index={at}
                    fonts={fonts}
                    pictures={pictures}
                    label={t.viewer.page(at + 1)}
                  />
                  {at + 1}
                </button>
              </li>
            ))}
          </ol>

          <div ref={stage} className="min-h-0 min-w-0 flex-1 overflow-auto">
            <div className="grid min-h-full w-max min-w-full place-items-center p-4">
              {room.width > 0 && room.height > 0 && (
                <Stage
                  key={sheet.page}
                  pdf={pdf}
                  draft={draft}
                  index={index}
                  fonts={fonts}
                  pictures={pictures}
                  room={room}
                  zoom={ZOOMS[zoom] ?? 1}
                  gesture={GESTURES[tool] ?? 'select'}
                  ink={{ color: colors.ink, width: penWidth }}
                  selected={selected}
                  onSelect={select}
                  onChange={changeItem}
                  onPoint={addText}
                  onArea={onArea}
                  onInk={(points) =>
                    addItem({
                      id: crypto.randomUUID(),
                      type: 'ink',
                      points,
                      width: penWidth,
                      color: colors.ink,
                    })
                  }
                />
              )}
            </div>
          </div>

          <aside
            aria-label={t.editor.properties}
            className="max-h-[38%] shrink-0 overflow-y-auto border-line bg-surface p-4 text-sm leading-relaxed max-lg:border-t lg:max-h-none lg:w-72 lg:border-l"
          >
            {panel()}
          </aside>
        </div>

        <footer className="flex items-center justify-center border-t border-line bg-surface px-1 sm:gap-x-3">
          <IconButton
            label={t.viewer.previous}
            disabled={index === 0}
            onClick={() => go(index - 1)}
          >
            <ChevronLeft size={20} aria-hidden />
          </IconButton>
          <span aria-live="polite" className="text-sm whitespace-nowrap font-semibold tabular-nums">
            {index + 1} / {count}
          </span>
          <IconButton
            label={t.viewer.next}
            disabled={index === count - 1}
            onClick={() => go(index + 1)}
          >
            <ChevronRight size={20} aria-hidden />
          </IconButton>
          <IconButton
            label={t.viewer.zoomOut}
            disabled={zoom === 0}
            onClick={() => setZoom(zoom - 1)}
          >
            <ZoomOut size={20} aria-hidden />
          </IconButton>
          <span className="w-12 text-center text-sm font-semibold tabular-nums">
            {Math.round((ZOOMS[zoom] ?? 1) * 100)}%
          </span>
          <IconButton
            label={t.viewer.zoomIn}
            disabled={zoom === ZOOMS.length - 1}
            onClick={() => setZoom(zoom + 1)}
          >
            <ZoomIn size={20} aria-hidden />
          </IconButton>
          <IconButton label={t.viewer.fit} disabled={zoom === 0} onClick={() => setZoom(0)}>
            <Maximize size={18} aria-hidden />
          </IconButton>
        </footer>
      </div>

      <input
        ref={picker}
        type="file"
        accept={PICTURES}
        aria-label={t.editor.tools.image}
        tabIndex={-1}
        className="sr-only"
        onChange={(event) => {
          const [file] = event.target.files ?? [];
          event.target.value = '';
          if (file) void addPicture(file, 0.4);
        }}
      />
      {signing && (
        <SignatureDialog
          onDone={(file) => void addPicture(file, 0.3)}
          onUpload={() => picker.current?.click()}
          onClose={() => setSigning(false)}
        />
      )}
    </dialog>
  );
}
