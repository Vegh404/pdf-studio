import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { act, fireEvent, render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { setLanguage } from '../../lib/i18n';
import { en } from '../../lib/i18n/en';
import { id } from '../../lib/i18n/id';
import { Chat } from './Chat';
import { findTopic, mentionedLinks, type TopicId } from './topics';

const QUESTIONS: [string, TopicId | null][] = [
  ['Cara menggabungkan PDF gimana?', 'merge'],
  ['gabung 3 file jadi satu', 'merge'],
  ['how do I combine two pdfs', 'merge'],
  ['mau memisahkan halaman pdf', 'split'],
  ['split pdf by page', 'split'],
  ['cara hapus halaman 3', 'organize'],
  ['memutar halaman yang miring', 'organize'],
  ['delete a page from my pdf', 'organize'],
  ['mengompres pdf', 'compress'],
  ['pdf saya kebesaran, mau diperkecil', 'compress'],
  ['make my pdf smaller', 'compress'],
  ['word ke pdf', 'officeToPdf'],
  ['ubah docx jadi pdf', 'officeToPdf'],
  ['convert excel to pdf', 'officeToPdf'],
  ['pdf ke word', 'pdfToOffice'],
  ['PDF -> Excel', 'pdfToOffice'],
  ['turn a pdf into powerpoint', 'pdfToOffice'],
  ['foto jadi pdf', 'imageToPdf'],
  ['jpg to pdf', 'imageToPdf'],
  ['pdf ke jpg', 'pdfToImage'],
  ['convert pdf to png', 'pdfToImage'],
  ['format apa saja yang bisa dikonversi', 'convert'],
  ['tambah gambar ke pdf', 'edit'],
  ['cara kasih watermark', 'watermark'],
  ['remove watermark from pdf', 'watermark'],
  ['tanda tangan di pdf bisa?', 'sign'],
  ['can I sign a document', 'sign'],
  ['do i have to sign up', 'account'],
  ['nomorin halaman pdf', 'numbers'],
  ['add page numbers', 'numbers'],
  ['hasil scan tidak bisa disalin', 'ocr'],
  ['copy text from image', 'ocr'],
  ['maksimal berapa mb?', 'limits'],
  ['file size limit', 'limits'],
  ['filenya disimpan berapa lama', 'retention'],
  ['when are my files deleted?', 'retention'],
  ['apakah aman?', 'privacy'],
  ['siapa yang bisa lihat file saya', 'privacy'],
  ['can the owner read my documents', 'privacy'],
  ['ini gratis?', 'free'],
  ['ada watermark gak', 'free'],
  ['how much does it cost', 'free'],
  ['harus login?', 'account'],
  ['pdf dikunci password', 'password'],
  ['remove password from pdf', 'password'],
  ['cara kunci pdf', 'password'],
  ['unlock pdf', 'password'],
  ['pdf dikunci gimana', 'password'],
  ['pdf rusak bisa dibenerin?', 'repair'],
  ['fix a broken pdf', 'repair'],
  ['kenapa upload gagal terus', 'failed'],
  ['i got an error', 'failed'],
  ['kenapa prosesnya lama banget', 'slow'],
  ['cara download hasilnya', 'download'],
  ['bisa di hp android?', 'mobile'],
  ['cara ganti tema', 'display'],
  ['ganti bahasa inggris', 'display'],
  ['hasilnya berantakan', 'quality'],
  ['kamu siapa', 'bot'],
  ['are you an AI?', 'bot'],
  ['owner kamu gimana orangnya?', 'maker'],
  ['siapa pemilik web ini', 'maker'],
  ['who is the owner', 'maker'],
  ['owner bisa liat file aku ga', 'privacy'],
  ['kok kamu ngolok', 'tease'],
  ['ih kamu ngeledek ya', 'tease'],
  ['why are you laughing at me', 'tease'],
  ['siapa yang bikin web ini', 'maker'],
  ['cara pakainya gimana', 'start'],
  ['what can you do', 'start'],
  ['halo lavi', 'hello'],
  ['makasih ya', 'thanks'],
  ['ngecilin pdf dong', 'compress'],
  ['pdf nya kegedean', 'compress'],
  ['gabungin pdf', 'merge'],
  ['misahin halaman', 'split'],
  ['muterin halaman', 'organize'],
  ['ngilangin halaman kosong', 'organize'],
  ['jadiin word jadi pdf', 'officeToPdf'],
  ['nulis di pdf', 'edit'],
  ['ngilangin password', 'password'],
  ['kok gak bisa upload', 'failed'],
  ['kok nggak kebuka', 'failed'],
  ["i can't open my file", 'failed'],
  ['filenya ilang', 'retention'],
  ['bingung nih', 'start'],
  ['ini web apa', 'start'],
  ['makasii', 'thanks'],
  ['siapa presiden indonesia', null],
  ['kucingnya siapa', null],
  ['translate pdf', null],
  ['resep nasi goreng', null],
  ['???', null],
];

const FACTS = { minutes: 10, fileMb: 0, files: 5, ai: true };

function open() {
  render(
    <QueryClientProvider
      client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}
    >
      <MemoryRouter>
        <Chat />
      </MemoryRouter>
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByRole('button', { name: 'Tanya Lavi' }));
}

const type = (text: string) => {
  const input = screen.getByRole('textbox', { name: 'Tanya apa aja soal PDF…' });
  fireEvent.change(input, { target: { value: text } });
  fireEvent.submit(input);
};

describe('Lavi', () => {
  beforeEach(() => {
    const limits = {
      retention_minutes: 10,
      max_upload_bytes: 20 * 1024 * 1024,
      max_files_per_job: 5,
    };
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => new Response(JSON.stringify({ tools: [], limits }))),
    );
  });

  it.each(QUESTIONS)('memahami "%s"', (question, topic) => {
    expect(findTopic(question)).toBe(topic);
  });

  it('mengenali pertanyaan yang ditawarkannya sendiri jika diketik', () => {
    for (const { chat } of [id, en]) {
      const topics = Object.entries(chat.topics);
      expect(topics.map(([, { question }]) => findTopic(question))).toEqual(
        topics.map(([key]) => key),
      );
    }
  });

  it('menjawab dengan batas yang berlaku dan menautkan tool', async () => {
    open();
    type('maksimal berapa mb?');
    expect(await screen.findByText(/Maksimal 20 MB per file.*5 file/)).toBeInTheDocument();
    type('cara menggabungkan pdf');
    expect(screen.getByRole('link', { name: 'Gabung PDF' })).toHaveAttribute(
      'href',
      '/tools/merge',
    );
    // Isi obrolan tidak pernah meninggalkan browser.
    expect(vi.mocked(fetch).mock.calls.map(([url]) => url)).toEqual(['/api/tools']);
  });

  it('mengaku tidak tahu dan ikut berganti bahasa', () => {
    open();
    type('resep nasi goreng');
    expect(screen.getByText(/belum tahu jawabannya/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole('button', { name: 'File aku disimpan berapa lama?' }));
    act(() => setLanguage('en'));
    expect(screen.getByText('resep nasi goreng')).toBeInTheDocument();
    expect(screen.getByText('How long are my files kept?')).toBeInTheDocument();
    expect(screen.getByText(/don’t have an answer/)).toBeInTheDocument();
  });

  describe('dengan AI', () => {
    let reply: () => Promise<Response>;
    const sent = () =>
      vi
        .mocked(fetch)
        .mock.calls.filter(([url]) => url === '/api/chat')
        .map(([, init]) => JSON.parse(String(init?.body)) as unknown);
    const answer = (text: string) => async () => new Response(JSON.stringify({ answer: text }));
    const start = async () => {
      open();
      await screen.findByText(/Dibantu AI/);
    };

    beforeEach(() => {
      const limits = { retention_minutes: 10, max_upload_bytes: 1, max_files_per_job: 5 };
      vi.stubGlobal(
        'fetch',
        vi.fn(async (url: string) =>
          url === '/api/chat'
            ? reply()
            : new Response(JSON.stringify({ tools: [], limits, assistant: true })),
        ),
      );
    });

    it('meneruskan yang tidak dikenalnya bersama obrolan sebelumnya', async () => {
      let release: (response: Response) => void = () => undefined;
      reply = () => new Promise((resolve) => (release = resolve));
      await start();
      type('gabungin pdf');
      expect(sent()).toEqual([]);
      type('kucingnya siapa');
      expect(screen.getByText('Lavi lagi mikir…')).toBeInTheDocument();
      type('pertanyaan kedua');
      expect(sent()).toEqual([
        {
          question: 'kucingnya siapa',
          history: [{ question: 'gabungin pdf', answer: id.chat.topics.merge.answer(FACTS) }],
        },
      ]);
      await act(async () => release(await answer('Coba Kompres PDF aja!')()));
      expect(screen.getByText('Coba Kompres PDF aja!')).toBeInTheDocument();
      expect(screen.getByRole('link', { name: 'Kompres PDF' })).toBeInTheDocument();
    });

    it('meneruskan pertanyaan panjang, dan memakai jawaban siap pakai jika gagal', async () => {
      reply = async () => new Response('{}', { status: 503 });
      await start();
      type('mau gabungin lima bab skripsi aku jadi satu file biar rapi');
      expect(await screen.findByText(/terus gabungin deh/)).toBeInTheDocument();
      expect(sent()).toHaveLength(1);
      type('resep nasi goreng');
      expect(await screen.findByText(/belum tahu jawabannya/)).toBeInTheDocument();
    });

    it('mengenali tool yang disebut dalam jawaban', () => {
      expect(
        mentionedLinks('Pakai OCR dulu, baru PDF ke Word. Jangan Gabung PDF.', id.chat.links),
      ).toEqual(['ocr', 'pdf-to-docx', 'merge']);
      expect(mentionedLinks('Use Images to PDF.', en.chat.links)).toEqual(['image-to-pdf']);
      expect(mentionedLinks('Soal privasi, aman kok.', id.chat.links)).toEqual([]);
    });
  });

  it('tertutup dengan Escape, mengembalikan fokus, dan mengingat obrolan', () => {
    open();
    type('halo');
    fireEvent.keyDown(screen.getByRole('dialog'), { key: 'Escape' });
    const launcher = screen.getByRole('button', { name: 'Tanya Lavi' });
    expect(launcher).toHaveFocus();
    fireEvent.click(launcher);
    expect(screen.getByText('Halo juga! Mau dibantu apa nih?')).toBeInTheDocument();
  });
});
