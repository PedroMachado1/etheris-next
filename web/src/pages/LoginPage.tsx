import { useState } from 'react';
import { LogIn, ShieldCheck, Trophy } from 'lucide-react';
import { gameApi, ApiClientError } from '../api/client';
import { PixelIcon } from '../components/PixelIcon';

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
      await gameApi.devLogin(userId.trim(), username.trim() || undefined);
      await onLoggedIn();
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : 'Falha no login de desenvolvimento.',
      );
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="min-h-screen flex items-center justify-center p-4 sm:p-6">
      <div className="stone-frame max-w-2xl w-full p-6 sm:p-8 space-y-6">
        <div className="flex flex-col items-center text-center space-y-3">
          <div className="flex items-center gap-2">
            <div className="slot-cell p-2">
              <PixelIcon kind="sword" size={28} />
            </div>
            <div className="slot-cell p-2">
              <PixelIcon kind="crown" size={28} />
            </div>
            <div className="slot-cell p-2">
              <PixelIcon kind="skill_ether" size={28} />
            </div>
          </div>

          <div className="stone-inset px-3 py-1 inline-flex items-center gap-2 text-xs font-pixel text-amber-200">
            <ShieldCheck className="w-4 h-4 text-amber-300" />
            ETHERIS REVOLUTION · COCKPIT UNDERKEEP
          </div>

          <h1 className="font-pixel text-xl sm:text-2xl text-amber-200 leading-snug">
            Adentre as 18 Regiões de Etheris
          </h1>

          <p className="text-base sm:text-lg text-[#d2c5ab] max-w-xl">
            Dungeon crawler tático em grupo de 4, exploração em primeira pessoa, combate
            por turnos sincronizado em tempo real com o bot Discord, facções, forja, 9
            profissões e linhagem roguelite.
          </p>
        </div>

        <div className="flex flex-col sm:flex-row gap-3">
          {oauthConfigured ? (
            <a
              href="/api/auth/login"
              className="stone-btn stone-btn-gold flex-1 py-3 px-4 font-pixel text-xs inline-flex items-center justify-center gap-2"
            >
              <LogIn className="w-4 h-4" />
              Entrar com Discord
            </a>
          ) : (
            <div className="stone-inset flex-1 p-3 text-sm text-amber-200 text-center">
              Discord OAuth2 não configurado neste servidor (`DISCORD_CLIENT_ID` /
              `DISCORD_CLIENT_SECRET`).
            </div>
          )}

          <button
            type="button"
            onClick={onOpenRankings}
            className="stone-btn py-3 px-4 font-pixel text-xs inline-flex items-center justify-center gap-2 text-amber-200"
          >
            <Trophy className="w-4 h-4 text-amber-300" />
            Rankings Públicos
          </button>
        </div>

        {devLoginEnabled && (
          <form onSubmit={handleDevLogin} className="stone-inset p-4 space-y-3">
            <div className="font-pixel text-[11px] uppercase tracking-wider text-amber-200">
              Dev Login (Modo Desenvolvimento)
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <input
                type="text"
                required
                value={userId}
                onChange={(e) => setUserId(e.target.value)}
                placeholder="Discord User ID (ex: 777001)"
                className="stone-inset px-3 py-2 text-base text-white placeholder-[#7f735e] focus:outline-none"
              />
              <input
                type="text"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="Nome de exibição (opcional)"
                className="stone-inset px-3 py-2 text-base text-white placeholder-[#7f735e] focus:outline-none"
              />
            </div>
            {error && <p className="text-sm text-rose-400">{error}</p>}
            <button
              type="submit"
              disabled={submitting}
              className="stone-btn stone-btn-ether w-full py-2.5 text-xs font-pixel"
            >
              {submitting ? 'Autenticando...' : 'Entrar no Modo Dev'}
            </button>
          </form>
        )}
      </div>
    </div>
  );
}
