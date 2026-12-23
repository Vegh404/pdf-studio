import { lazy, Suspense } from 'react';
import { Navigate, Route, Routes } from 'react-router';
import { ErrorBoundary } from '../components/ErrorBoundary';
import { Layout } from '../components/Layout';
import { useText } from '../lib/i18n';
import { AboutPage } from '../pages/AboutPage';
import { HomePage } from '../pages/HomePage';
import { NotFoundPage } from '../pages/NotFoundPage';
import { PrivacyPage } from '../pages/PrivacyPage';
import { ToolsPage } from '../pages/ToolsPage';

// Membawa seluruh kode pengolah dokumen, jadi tidak ikut dimuat di halaman lain.
const ToolPage = lazy(() =>
  import('../pages/ToolPage').then((module) => ({ default: module.ToolPage })),
);

const AdminPage = lazy(() => import('../pages/AdminPage'));

export function AppRoutes() {
  const t = useText();
  return (
    <Routes>
      <Route
        path="admin/:tab?"
        element={
          <ErrorBoundary>
            <Suspense fallback={null}>
              <AdminPage />
            </Suspense>
          </ErrorBoundary>
        }
      />
      <Route element={<Layout />}>
        <Route index element={<HomePage />} />
        <Route path="tools" element={<ToolsPage />} />
        <Route
          path="tools/:toolId"
          element={
            <Suspense
              fallback={
                <p role="status" className="pt-12 text-muted">
                  {t.common.loadingTool}
                </p>
              }
            >
              <ToolPage />
            </Suspense>
          }
        />
        <Route path="about" element={<AboutPage />} />
        <Route path="privacy" element={<PrivacyPage />} />
        <Route path="privasi" element={<Navigate to="/privacy" replace />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  );
}
