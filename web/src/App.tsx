import { useCallback, useEffect, useState } from 'react';
import { ApiClientError, gameApi } from './api/client';
import type { AuthMeResponse, CockpitResponse } from './api/types';
import { useCockpitSync } from './hooks/useCockpitSync';
import { CharacterCreatorPage } from './pages/CharacterCreatorPage';
import { CockpitPage } from './pages/CockpitPage';
import { LoginPage } from './pages/LoginPage';
import { RankingsPage } from './pages/RankingsPage';

export function App() {
  const [auth, setAuth] = useState<AuthMeResponse | null>(null);
  const [cockpit, setCockpit] = useState<CockpitResponse | null>(null);
  const [publicRankingsMode, setPublicRankingsMode] = useState(false);
  const [notice, setNotice] = useState<{
    kind: 'ok' | 'err' | 'conflict';
    text: string;
  } | null>(null);

  const handleError = useCallback((err: unknown) => {
    if (err instanceof ApiClientError) {
      setNotice({
        kind: err.isConflict ? 'conflict' : 'err',
        text: err.isConflict
          ? 'Estado atualizado no Discord/servidor (409). Sincronizando painel automaticamente...'
          : err.message,
      });
    } else {
      setNotice({
        kind: 'err',
        text: 'Erro inesperado ao comunicar com a API do Etheris.',
      });
    }
  }, []);

  const { syncStatus, refreshCockpit, recordCockpitVersion } = useCockpitSync({
    enabled: Boolean(auth?.authenticated),
    onCockpitUpdate: (next) => {
      setCockpit(next);
    },
    onSyncError: handleError,
  });

  const handleCockpitUpdate = useCallback(
    (next: CockpitResponse, message?: string) => {
      recordCockpitVersion(next);
      setCockpit(next);
      if (message) {
        setNotice({ kind: 'ok', text: message });
      }
    },
    [recordCockpitVersion],
  );

  const loadSessionAndCockpit = useCallback(async () => {
    try {
      const me = await gameApi.authMe();
      setAuth(me);
      if (me.authenticated) {
        const next = await gameApi.getCockpit();
        recordCockpitVersion(next);
        setCockpit(next);
      } else {
        setCockpit(null);
      }
    } catch (err) {
      handleError(err);
    }
  }, [handleError, recordCockpitVersion]);

  useEffect(() => {
    void loadSessionAndCockpit();
  }, [loadSessionAndCockpit]);

  async function handleLogout() {
    await gameApi.logout();
    setAuth((prev) => (prev ? { ...prev, authenticated: false, user: null } : null));
    setCockpit(null);
    setPublicRankingsMode(false);
    setNotice(null);
  }

  if (!auth) {
    return (
      <div className="min-h-screen flex items-center justify-center p-6">
        <div className="stone-frame px-6 py-4 font-pixel text-xs text-amber-200">
          Conectando ao Etheris Revolution...
        </div>
      </div>
    );
  }

  if (!auth.authenticated) {
    if (publicRankingsMode) {
      return (
        <div className="max-w-5xl mx-auto p-4 sm:p-6">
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
        onLoggedIn={loadSessionAndCockpit}
        onOpenRankings={() => setPublicRankingsMode(true)}
      />
    );
  }

  if (!cockpit) {
    return (
      <div className="min-h-screen flex items-center justify-center p-6">
        <div className="stone-frame px-6 py-4 font-pixel text-xs text-amber-200">
          Carregando Cockpit Underkeep...
        </div>
      </div>
    );
  }

  if (!cockpit.character) {
    return (
      <div className="space-y-2">
        {notice && (
          <div className="max-w-6xl mx-auto px-4 pt-3">
            <div className="stone-frame px-3 py-2 text-sm text-rose-200 border-rose-700 flex justify-between">
              <span>{notice.text}</span>
              <button
                type="button"
                onClick={() => setNotice(null)}
                className="stone-btn px-2 text-xs"
              >
                ✕
              </button>
            </div>
          </div>
        )}
        <CharacterCreatorPage
          username={auth.user?.username ?? 'Aventureiro'}
          account={cockpit.account}
          onCreated={(next, msg) => handleCockpitUpdate(next, msg)}
          onRefreshAccount={() => refreshCockpit('manual')}
          onLogout={handleLogout}
          onError={handleError}
        />
      </div>
    );
  }

  return (
    <CockpitPage
      user={auth.user}
      cockpit={cockpit}
      syncStatus={syncStatus}
      notice={notice}
      onDismissNotice={() => setNotice(null)}
      onNotify={(text) => setNotice({ kind: 'ok', text })}
      onError={handleError}
      onCockpitUpdate={handleCockpitUpdate}
      onSyncNow={() => refreshCockpit('manual')}
      onLogout={handleLogout}
    />
  );
}

export default App;
