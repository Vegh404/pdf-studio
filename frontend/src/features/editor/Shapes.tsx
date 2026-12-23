import type { ReactNode, SVGProps } from 'react';
import { cssFont, FIRST_BASELINE, fontId, LINE_HEIGHT, type Fonts } from './fonts';
import { shownTransform, turnedSize, type Area } from './geometry';
import { pageStamps, type Draft, type Item } from './model';

/** Alamat gambar yang bisa ditampilkan browser, menurut kunci asetnya. */
export type Pictures = ReadonlyMap<string, { url: string }>;

const place = ({ x, y, angle }: { x: number; y: number; angle: number }) =>
  `translate(${x} ${y}) rotate(${angle})`;

const sides = ({ x, y, width, height }: Area) => ({ x, y, width, height });

export function Shape({ item, pictures }: { item: Item; pictures: Pictures }) {
  switch (item.type) {
    case 'text': {
      const { text, size, font, bold, color, opacity } = item;
      return (
        <g transform={place(item)} opacity={opacity}>
          {text.split('\n').map((line, index) => (
            <text
              key={index}
              y={size * (FIRST_BASELINE + LINE_HEIGHT * index)}
              fontSize={size}
              fill={color}
              // Server menulis huruf satu per satu tanpa kerning dan ligatur.
              style={{
                fontFamily: cssFont(fontId(font, bold)),
                fontKerning: 'none',
                fontVariantLigatures: 'none',
                fontSynthesis: 'none',
                whiteSpace: 'pre',
              }}
            >
              {line}
            </text>
          ))}
        </g>
      );
    }
    case 'image':
      return (
        <image
          href={pictures.get(item.asset)?.url}
          transform={place(item)}
          width={item.width}
          height={item.height}
          opacity={item.opacity}
          preserveAspectRatio="none"
        />
      );
    case 'cover':
      return <rect {...sides(item)} fill={item.color} />;
    case 'mark':
      return item.areas.map((area, index) => (
        <rect
          key={index}
          {...sides(area)}
          fill={item.color}
          style={item.kind === 'highlight' ? { mixBlendMode: 'multiply' } : undefined}
        />
      ));
    case 'ink':
      return (
        <polyline
          points={inkPoints(item.points)}
          fill="none"
          stroke={item.color}
          strokeWidth={item.width}
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      );
  }
}

/** Ketukan tunggal tetap digambar sebagai titik, sama seperti hasil ekspor. */
export const inkPoints = (points: { x: number; y: number }[]) => {
  const [first] = points;
  const all = first && points.length === 1 ? [first, { x: first.x + 0.01, y: first.y }] : points;
  return all.map(({ x, y }) => `${x},${y}`).join(' ');
};

interface LayerProps extends Omit<SVGProps<SVGSVGElement>, 'children'> {
  draft: Draft;
  index: number;
  fonts: Fonts;
  pictures: Pictures;
  /** Membungkus setiap objek yang bisa dipilih. */
  wrap?: (item: Item, shape: ReactNode) => ReactNode;
  children?: ReactNode;
}

/** Semua tambahan pada satu halaman, digambar di atas halaman aslinya. */
export function PageLayer({
  draft,
  index,
  fonts,
  pictures,
  wrap = (_, shape) => shape,
  children,
  ...rest
}: LayerProps) {
  const sheet = draft.sheets[index];
  if (!sheet) return null;
  const { size, rotate, crop, items } = sheet;
  const { width, height } = turnedSize(size, rotate);
  const stamps = pageStamps(draft, index, fonts);
  const stamp = (id: string) =>
    stamps
      .filter((item) => item.id === id)
      .map((item) => <Shape key={id} item={item} pictures={pictures} />);
  return (
    <svg {...rest} viewBox={`0 0 ${width} ${height}`}>
      <g transform={shownTransform(size, rotate)}>
        {stamp('watermark')}
        {items.map((item) => (
          <g key={item.id}>{wrap(item, <Shape item={item} pictures={pictures} />)}</g>
        ))}
        {stamp('number')}
        {crop && (
          <path
            d={`M0 0H${size.width}V${size.height}H0Z M${crop.x} ${crop.y}v${crop.height}h${crop.width}v${-crop.height}Z`}
            fillRule="evenodd"
            className="pointer-events-none fill-black/55"
          />
        )}
        {children}
      </g>
    </svg>
  );
}
