import { useCallback, useEffect, useState } from 'react';
import {
  LayoutDashboard,
  Pickaxe,
  Shield,
  Swords,
  Trophy,
  LogOut,
  RefreshCw,
} from 'lucide-react';
import { api, ApiClientError } from './api/client';
import type { AuthMeResponse, OverviewResponse } from './api/types';
import { LoginPage } from './pages/LoginPage';
import { OverviewPage } from './pages/OverviewPage';
import { IdlePage } from './pages/IdlePage';
import { EquipmentPage } from './pages/EquipmentPage';
import { AutoFarmBestiaryPage } from './pages/AutoFarmBestiaryPage';
import { RankingsPage } from './pages/RankingsPage';

type TabKey = 'overview' | 'idle' | 'equipment' | 'autofarm' | 'rankings';

export function App() {
  const [auth, setAuth] = useState<AuthMeResponse | null>(null);
  const [overview, setOverview] = useState<OverviewResponse | null>(null);
  const [tab, setTab] = useState<TabKey>('overview');
  const [publicRankingsMode, setPublicRankingsMode] = useState(false);
  const [notice, setNotice] = useState<{ kind: 'ok' | 'err' | 'conflict'; text: string } | null>(
    null,
  );

  const handleError = useCallback((err: unknown) => {
    if (err instanceof ApiClientError) {
      setNotice({
        kind: err.isConflict ? 'conflict' : 'err',
        text: err.message,
      });
    } else {
      setNotice({ kind: 'err', text: 'Erro inesperado ao comunicar com a API.' });
    }
  }, []);

  const loadSessionAndOverview = useCallback(async () => {
    try {
      const me = await api.get<AuthMeResponse>('/api/auth/me');
      setAuth(me);
      if (me.authenticated) {
        const ov = await api.get<OverviewResponse>('/api/me/overview');
        setOverview(ov);
      } else {
        setOverview(null);
      }
    } catch (err) {
      handleError(err);
    }
  }, [handleError]);

  useEffect(() => {
    void loadSessionAndOverview();
  }, [loadSessionAndOverview]);

  async function handleLogout() {
    await api.post('/api/auth/logout');
    setAuth((prev) => (prev ? { ...prev, authenticated: false, user: null } : null));
    setOverview(null);
    setPublicRankingsMode(false);
  }

  if (!auth) {
    return (
      <div className="min-h-screen flex items-center justify-center text-sm text-slate-400">
        Conectando ao Etheris Next...
      </div>
    );
  }

  if (!auth.authenticated) {
    if (publicRankingsMode) {
      return (
        <div className="max-w-5xl mx-auto p-6">
          <RankingsPage
            showBackToLogin
            onBack={() => setPublicRankingsMode(false)}
            onError={handleError}
          />
        </div>
      );
    }
    return (
      <LoginPage
        oauthConfigured={auth.oauth_configured}
        devLoginEnabled={auth.dev_login_enabled}
        onLoggedIn={loadSessionAndOverview}
        onOpenRankings={() => setPublicRankingsMode(true)}
      />
    );
  }

  const navItems: { key: TabKey; label: string; icon: typeof LayoutDashboard }[] = [
    { key: 'overview', label: 'Visão Geral', icon: LayoutDashboard },
    { key: 'idle', label: 'Idle & Profissões', icon: Pickaxe },
    { key: 'equipment', label: 'Equipamentos & Forja', icon: Shield },
    { key: 'autofarm', label: 'Auto-Farm & Bestiário', icon: Swords },
    { key: 'rankings', label: 'Rankings', icon: Trophy },
  ];

  return (
    <div className="min-h-screen flex flex-col">
      <header className="border-b border-slate-800 bg-slate-950/90 backdrop-blur sticky top-0 z-20">
        <div className="max-w-6xl mx-auto px-4 py-3 flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-3">
            <span className="text-lg font-bold tracking-tight text-white">Etheris Next</span>
            <span className="text-xs px-2 py-0.5 rounded-full bg-slate-800 text-slate-300">
              Painel Web
            </span>
          </div>

          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={() => void loadSessionAndOverview()}
              title="Sincronizar com MongoDB"
              className="rounded-lg border border-slate-800 bg-slate-900 hover:bg-slate-800 p-2 text-slate-300 cursor-pointer"
            >
              <RefreshCw className="w-4 h-4" />
            </button>
            {auth.user?.avatar_url && (
              <img
                src={auth.user.avatar_url}
                alt={auth.user.username}
                className="w-7 h-7 rounded-full border border-slate-700"
              />
            )}
            <span className="text-xs font-medium text-slate-200">{auth.user?.username}</span>
            <button
              type="button"
              onClick={handleLogout}
              className="inline-flex items-center gap-1 rounded-lg bg-slate-800 hover:bg-slate-700 px-2.5 py-1.5 text-xs text-slate-200 cursor-pointer"
            >
              <LogOut className="w-3.5 h-3.5" />
              Sair
            </button>
          </div>
        </div>

        <nav className="max-w-6xl mx-auto px-4 pb-2 flex flex-wrap gap-1.5">
          {navItems.map((item) => {
            const Icon = item.icon;
            const active = tab === item.key;
            return (
              <button
                key={item.key}
                type="button"
                onClick={() => {
                  setNotice(null);
                  setTab(item.key);
                }}
                className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium transition cursor-pointer ${
                  active
                    ? 'bg-indigo-600 text-white'
                    : 'text-slate-400 hover:text-white hover:bg-slate-800/70'
                }`}
              >
                <Icon className="w-3.5 h-3.5" />
                {item.label}
              </button>
            );
          })}
        </nav>
      </header>

      <main className="max-w-6xl w-full mx-auto px-4 py-6 space-y-5 flex-1">
        {notice && (
          <div
            className={`rounded-xl border px-4 py-3 text-xs flex items-center justify-between gap-3 ${
              notice.kind === 'ok'
                ? 'border-emerald-500/40 bg-emerald-500/10 text-emerald-200'
                : notice.kind === 'conflict'
                  ? 'border-amber-500/40 bg-amber-500/15 text-amber-200'
                  : 'border-rose-500/40 bg-rose-500/10 text-rose-200'
            }`}
          >
            <span>{notice.text}</span>
            <div className="flex items-center gap-2 shrink-0">
              {notice.kind === 'conflict' && (
                <button
                  type="button"
                  onClick={() => void loadSessionAndOverview()}
                  className="rounded-lg bg-amber-600 px-2.5 py-1 font-semibold text-white cursor-pointer"
                >
                  Recarregar
                </button>
              )}
              <button
                type="button"
                onClick={() => setNotice(null)}
                className="text-slate-400 hover:text-white cursor-pointer"
              >
                ✕
              </button>
            </div>
          </div>
        )}

        {tab === 'overview' && overview && (
          <OverviewPage
            overview={overview}
            onRefresh={loadSessionAndOverview}
            onNotify={(text) => setNotice({ kind: 'ok', text })}
            onError={handleError}
          />
        )}
        {tab === 'idle' && (
          <IdlePage
            onRefreshOverview={loadSessionAndOverview}
            onNotify={(text) => setNotice({ kind: 'ok', text })}
            onError={handleError}
          />
        )}
        {tab === 'equipment' && (
          <EquipmentPage
            onRefreshOverview={loadSessionAndOverview}
            onNotify={(text) => setNotice({ kind: 'ok', text })}
            onError={handleError}
          />
        )}
        {tab === 'autofarm' && (
          <AutoFarmBestiaryPage
            onRefreshOverview={loadSessionAndOverview}
            onNotify={(text) => setNotice({ kind: 'ok', text })}
            onError={handleError}
          />
        )}
        {tab === 'rankings' && <RankingsPage onError={handleError} />}
      </main>
    </div>
  );
}

export default App;
