import { useState } from 'react';
import { Trophy, LogIn, ShieldCheck } from 'lucide-react';
import { api, ApiClientError } from '../api/client';

interface Props {
  oauthConfigured: boolean;
  devLoginEnabled: boolean;
  onLoggedIn: () => Promise<void>;
  onOpenRankings: () => void;
}

export function LoginPage({
  oauthConfigured,
  devLoginEnabled,
  onLoggedIn,
  onOpenRankings,
}: Props) {
  const [userId, setUserId] = useState('');
  const [username, setUsername] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  async function handleDevLogin(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      await api.post('/api/auth/dev-login', {
        user_id: userId.trim(),
        username: username.trim() || undefined,
      });
      await onLoggedIn();
    } catch (err) {
      setError(err instanceof ApiClientError ? err.message : 'Falha no login de desenvolvimento.');
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="min-h-screen flex items-center justify-center p-6">
      <div className="max-w-xl w-full rounded-2xl border border-slate-800 bg-slate-900/80 p-8 shadow-2xl space-y-6">
        <div className="space-y-2 text-center">
          <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-indigo-500/15 border border-indigo-500/30 text-indigo-300 text-xs font-medium">
            <ShieldCheck className="w-4 h-4" />
            Etheris Next · Painel do Aventureiro
          </div>
          <h1 className="text-3xl font-bold tracking-tight text-white">
            Gerencie sua Linhagem e Progresso
          </h1>
          <p className="text-sm text-slate-400">
            Sincronizado em tempo real com o bot Discord: acompanhe Idle offline, 9 profissões,
            equipamentos em 8 slots, forja, refino, Auto-Farm seguro e Bestiário.
          </p>
        </div>

        <div className="flex flex-col sm:flex-row gap-3">
          {oauthConfigured ? (
            <a
              href="/api/auth/login"
              className="flex-1 inline-flex items-center justify-center gap-2 rounded-xl bg-indigo-600 hover:bg-indigo-500 text-white font-semibold py-3 px-4 transition"
            >
              <LogIn className="w-4 h-4" />
              Entrar com Discord
            </a>
          ) : (
            <div className="flex-1 rounded-xl border border-amber-500/30 bg-amber-500/10 text-amber-200 text-xs p-3 text-center">
              Discord OAuth2 não configurado neste servidor (`DISCORD_CLIENT_ID` /
              `DISCORD_CLIENT_SECRET`).
            </div>
          )}

          <button
            type="button"
            onClick={onOpenRankings}
            className="inline-flex items-center justify-center gap-2 rounded-xl border border-slate-700 bg-slate-800/80 hover:bg-slate-800 text-slate-200 font-medium py-3 px-4 transition cursor-pointer"
          >
            <Trophy className="w-4 h-4 text-amber-400" />
            Rankings Públicos
          </button>
        </div>

        {devLoginEnabled && (
          <form
            onSubmit={handleDevLogin}
            className="rounded-xl border border-slate-800 bg-slate-950/60 p-4 space-y-3"
          >
            <div className="text-xs font-semibold uppercase tracking-wider text-slate-400">
              Dev Login (Modo Desenvolvimento)
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <input
                type="text"
                required
                value={userId}
                onChange={(e) => setUserId(e.target.value)}
                placeholder="Discord User ID (ex: 777001)"
                className="rounded-lg bg-slate-900 border border-slate-700 px-3 py-2 text-sm text-white placeholder-slate-500 focus:outline-none focus:border-indigo-500"
              />
              <input
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="Nome de exibição (opcional)"
                className="rounded-lg bg-slate-900 border border-slate-700 px-3 py-2 text-sm text-white placeholder-slate-500 focus:outline-none focus:border-indigo-500"
              />
            </div>
            {error && <p className="text-xs text-rose-400">{error}</p>}
            <button
              type="submit"
              disabled={submitting}
              className="w-full rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-600 text-sm font-medium text-white py-2 transition disabled:opacity-50 cursor-pointer"
            >
              {submitting ? 'Autenticando...' : 'Entrar no Modo Dev'}
            </button>
          </form>
        )}
      </div>
    </div>
  );
}
