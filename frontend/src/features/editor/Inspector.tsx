import { useState, type ReactNode } from 'react';
import { useText } from '../../lib/i18n';
import type { FontFamily } from './fonts';
import {
  MAX_FONT,
  MIN_FONT,
  NUMBER_PLACES,
  type Item,
  type Numbering,
  type Watermark,
} from './model';

const FIELD = 'h-11 w-full rounded-lg border border-line bg-canvas px-3';

export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="block text-sm font-semibold">
      <span className="mb-1 block">{label}</span>
      {children}
    </label>
  );
}

export function NumberField(props: {
  label: string;
  value: number;
  min: number;
  max: number;
  onChange: (value: number) => void;
}) {
  const { label, value, min, max, onChange } = props;
  // Isian boleh kosong atau di luar batas selama masih diketik.
  const [typed, setTyped] = useState<string | null>(null);
  return (
    <Field label={label}>
      <input
        type="number"
        min={min}
        max={max}
        step="any"
        value={typed ?? value}
        onChange={(event) => {
          setTyped(event.target.value);
          const next = event.target.valueAsNumber;
          if (next >= min && next <= max) onChange(next);
        }}
        onBlur={() => setTyped(null)}
        className={FIELD}
      />
    </Field>
  );
}

export function Color(props: { value: string; onChange: (value: string) => void }) {
  const t = useText();
  return (
    <Field label={t.editor.fields.color}>
      <input
        type="color"
        value={props.value}
        onChange={(event) => props.onChange(event.target.value)}
        className="h-11 w-full cursor-pointer rounded-lg border border-line bg-canvas p-1"
      />
    </Field>
  );
}

function Opacity(props: { value: number; onChange: (value: number) => void }) {
  const t = useText();
  return (
    <Field label={t.editor.fields.opacity(Math.round(props.value * 100))}>
      <input
        type="range"
        min={5}
        max={100}
        step={5}
        value={Math.round(props.value * 100)}
        onChange={(event) => props.onChange(event.target.valueAsNumber / 100)}
        className="h-11 w-full accent-brand"
      />
    </Field>
  );
}

function Check(props: { label: string; value: boolean; onChange: (value: boolean) => void }) {
  return (
    <label className="flex min-h-11 cursor-pointer items-center gap-2 text-sm font-semibold">
      <input
        type="checkbox"
        checked={props.value}
        onChange={(event) => props.onChange(event.target.checked)}
        className="size-5 accent-brand"
      />
      {props.label}
    </label>
  );
}

export const GRID = 'grid grid-cols-2 gap-3 lg:grid-cols-1';

export function ItemFields({ item, onChange }: { item: Item; onChange: (item: Item) => void }) {
  const { editor } = useText();
  switch (item.type) {
    case 'text':
      return (
        <div className={GRID}>
          <div className="col-span-full">
            <Field label={editor.fields.text}>
              <textarea
                // Teks baru langsung bisa diketik.
                autoFocus={item.text === ''}
                rows={3}
                value={item.text}
                placeholder={editor.fields.textHint}
                onChange={(event) => onChange({ ...item, text: event.target.value })}
                className="w-full rounded-lg border border-line bg-canvas px-3 py-2"
              />
            </Field>
          </div>
          <Field label={editor.fields.font}>
            <select
              value={item.font}
              onChange={(event) => onChange({ ...item, font: event.target.value as FontFamily })}
              className={FIELD}
            >
              {(['sans', 'serif', 'mono'] as const).map((font) => (
                <option key={font} value={font}>
                  {editor.fonts[font]}
                </option>
              ))}
            </select>
          </Field>
          <NumberField
            label={editor.fields.size}
            value={item.size}
            min={MIN_FONT}
            max={MAX_FONT}
            onChange={(size) => onChange({ ...item, size })}
          />
          <Color value={item.color} onChange={(color) => onChange({ ...item, color })} />
          <Opacity value={item.opacity} onChange={(opacity) => onChange({ ...item, opacity })} />
          <Check
            label={editor.fields.bold}
            value={item.bold}
            onChange={(bold) => onChange({ ...item, bold })}
          />
        </div>
      );
    case 'image':
      return (
        <Opacity value={item.opacity} onChange={(opacity) => onChange({ ...item, opacity })} />
      );
    case 'ink':
      return (
        <div className={GRID}>
          <Color value={item.color} onChange={(color) => onChange({ ...item, color })} />
          <NumberField
            label={editor.fields.width}
            value={item.width}
            min={0.5}
            max={40}
            onChange={(width) => onChange({ ...item, width })}
          />
        </div>
      );
    default:
      return <Color value={item.color} onChange={(color) => onChange({ ...item, color })} />;
  }
}

export function WatermarkFields(props: { value: Watermark; onChange: (value: Watermark) => void }) {
  const { editor } = useText();
  const { value, onChange } = props;
  return (
    <div className={GRID}>
      <div className="col-span-full">
        <Field label={editor.fields.text}>
          <input
            type="text"
            value={value.text}
            maxLength={200}
            onChange={(event) => onChange({ ...value, text: event.target.value })}
            className={FIELD}
          />
        </Field>
      </div>
      <NumberField
        label={editor.fields.size}
        value={value.size}
        min={MIN_FONT}
        max={MAX_FONT}
        onChange={(size) => onChange({ ...value, size })}
      />
      <Color value={value.color} onChange={(color) => onChange({ ...value, color })} />
      <Opacity value={value.opacity} onChange={(opacity) => onChange({ ...value, opacity })} />
      <div>
        <Check
          label={editor.fields.diagonal}
          value={value.diagonal}
          onChange={(diagonal) => onChange({ ...value, diagonal })}
        />
        <Check
          label={editor.fields.bold}
          value={value.bold}
          onChange={(bold) => onChange({ ...value, bold })}
        />
      </div>
    </div>
  );
}

export function NumberingFields(props: { value: Numbering; onChange: (value: Numbering) => void }) {
  const { editor } = useText();
  const { value, onChange } = props;
  return (
    <div className={GRID}>
      <Field label={editor.fields.place}>
        <select
          value={value.place}
          onChange={(event) =>
            onChange({ ...value, place: event.target.value as Numbering['place'] })
          }
          className={FIELD}
        >
          {NUMBER_PLACES.map((place) => (
            <option key={place} value={place}>
              {editor.places[place]}
            </option>
          ))}
        </select>
      </Field>
      <NumberField
        label={editor.fields.start}
        value={value.start}
        min={0}
        max={100000}
        onChange={(start) => onChange({ ...value, start: Math.round(start) })}
      />
      <NumberField
        label={editor.fields.size}
        value={value.size}
        min={MIN_FONT}
        max={72}
        onChange={(size) => onChange({ ...value, size })}
      />
      <Color value={value.color} onChange={(color) => onChange({ ...value, color })} />
      <Check
        label={editor.fields.withTotal}
        value={value.withTotal}
        onChange={(withTotal) => onChange({ ...value, withTotal })}
      />
      <Check
        label={editor.fields.skipFirst}
        value={value.skipFirst}
        onChange={(skipFirst) => onChange({ ...value, skipFirst })}
      />
    </div>
  );
}
