import { useCallback, useEffect, useRef, useState } from 'react';
import { ApiError, uploadFile, type PageEdit } from '../../lib/api';
import { useFonts } from './fonts';
import type { Size } from './geometry';
import { useHistory } from './history';
import { newDraft, toPages, unsupportedCharacters, usedAssets, usedFonts } from './model';

export interface Picture extends Size {
  file: File;
  url: string;
}

/** Isi editan hanya ada di memori halaman ini, sampai disimpan ke PDF. */
export function useEditor(sizes: Size[], jobId: string) {
  const [initial] = useState(() => newDraft(sizes));
  const history = useHistory(initial);
  const draft = history.present;
  const [saved, setSaved] = useState(initial);
  const [pictures, setPictures] = useState<ReadonlyMap<string, Picture>>(new Map());
  const uploaded = useRef(new Map<string, string>());
  const { fonts, failed: fontsFailed, retry: retryFonts } = useFonts(usedFonts(draft));
  const unsupported = unsupportedCharacters(draft, fonts);
  const unsaved = draft !== saved;

  useEffect(() => {
    if (!unsaved) return;
    const warn = (event: BeforeUnloadEvent) => event.preventDefault();
    window.addEventListener('beforeunload', warn);
    return () => window.removeEventListener('beforeunload', warn);
  }, [unsaved]);

  const urls = useRef<string[]>([]);
  useEffect(() => {
    const created = urls.current;
    return () => created.forEach((url) => URL.revokeObjectURL(url));
  }, []);

  /** Gambar baru diunggah saat disimpan, jadi yang batal dipakai tidak pernah terkirim. */
  const addPicture = useCallback(async (file: File) => {
    let bitmap: ImageBitmap;
    try {
      bitmap = await createImageBitmap(file);
    } catch {
      throw new ApiError('CORRUPT_FILE');
    }
    const { width, height } = bitmap;
    bitmap.close();
    const id = crypto.randomUUID();
    const url = URL.createObjectURL(file);
    urls.current.push(url);
    setPictures((current) => new Map(current).set(id, { file, url, width, height }));
    return { id, width, height };
  }, []);

  const save = async (): Promise<PageEdit[]> => {
    for (const id of usedAssets(draft)) {
      const picture = pictures.get(id);
      if (!picture || uploaded.current.has(id)) continue;
      const { signal } = new AbortController();
      const { file } = await uploadFile(jobId, picture.file, () => undefined, signal, 'images');
      uploaded.current.set(id, file.id);
    }
    const pages = toPages(draft, fonts, uploaded.current);
    setSaved(draft);
    return pages;
  };

  const fontsReady = usedFonts(draft).every((id) => fonts[id]);
  return {
    ...history,
    draft,
    fonts,
    fontsFailed,
    retryFonts,
    pictures,
    addPicture,
    unsupported,
    changed: draft !== initial,
    unsaved,
    ready: draft !== initial && fontsReady && unsupported.length === 0,
    save,
  };
}

export type Editor = ReturnType<typeof useEditor>;
