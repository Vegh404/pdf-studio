import { lazy, Suspense } from 'react';
import { Route, Routes } from 'react-router';
import { Layout } from '../components/Layout';
import { HomePage } from '../pages/HomePage';
import { NotFoundPage } from '../pages/NotFoundPage';
import { PrivacyPage } from '../pages/PrivacyPage';
import { ToolsPage } from '../pages/ToolsPage';

// Membawa seluruh kode pengolah dokumen, jadi tidak ikut dimuat di halaman lain.
const ToolPage = lazy(() =>
  import('../pages/ToolPage').then((module) => ({ default: module.ToolPage })),
);

export function AppRoutes() {
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route index element={<HomePage />} />
        <Route path="tools" element={<ToolsPage />} />
        <Route
          path="tools/:toolId"
          element={
            <Suspense
              fallback={
                <p role="status" className="pt-12 text-muted">
                  Memuat tool�
                </p>
              }
            >
              <ToolPage />
            </Suspense>
          }
        />
        <Route path="privasi" element={<PrivacyPage />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  );
}
