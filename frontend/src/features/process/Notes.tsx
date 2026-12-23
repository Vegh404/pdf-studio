interface Props {
  title: string;
  items: string[];
}

/** Batasan yang perlu diketahui sebelum memproses, supaya hasilnya tidak mengejutkan. */
export function Notes({ title, items }: Props) {
  return (
    <div className="mt-4 rounded-xl bg-edit/12 px-4 py-3 text-sm leading-relaxed">
      <p className="font-bold">{title}</p>
      <ul className="mt-1 list-disc space-y-1 pl-5">
        {items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </div>
  );
}
