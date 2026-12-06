import { useEffect, useState } from 'react';
import { ArrowLeft, Trophy } from 'lucide-react';
import { gameApi } from '../api/client';
import type { RankingsResponse } from '../api/types';

interface Props {
  showBackToLogin?: boolean;
  onBack?: () => void;
  onError: (err: unknown) => void;
}

export function RankingsPage({ showBackToLogin, onBack, onError }: Props) {
  const [region, setRegion] = useState('global');
  const [mode, setMode] = useState<'pl' | 'orbs'>('pl');
  const [data, setData] = useState<RankingsResponse | null>(null);

  useEffect(() => {
    let active = true;
    gameApi
      .getRankings(region)
      .then((res) => {
        if (active) setData(res);
      })
      .catch(onError);
    return () => {
      active = false;
    };
  }, [region, onError]);

  const rows = mode === 'pl' ? (data?.pl_ranking ?? []) : (data?.orbs_ranking ?? []);

  return (
    <div className="space-y-4">
      <div className="stone-frame p-4 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          {showBackToLogin && onBack && (
            <button
              type="button"
              onClick={onBack}
              className="stone-btn p-2 text-amber-200"
              aria-label="Voltar"
            >
              <ArrowLeft className="w-4 h-4" />
            </button>
          )}
          <div>
            <h2 className="font-pixel text-sm sm:text-base text-amber-200 flex items-center gap-2">
              <Trophy className="w-4 h-4 text-amber-300" />
              Rankings de Aventureiros Vivos
            </h2>
            <p className="text-sm text-[#c2b59a]">
              Personagens caídos saem automaticamente dos rankings ativos.
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <select
            value={region}
            onChange={(e) => setRegion(e.target.value)}
            className="stone-inset px-3 py-1.5 text-sm text-white"
          >
            {(data?.available_regions ?? [{ key: 'global', label: 'Global' }]).map((r) => (
              <option key={r.key} value={r.key}>
                {r.label}
              </option>
            ))}
          </select>

          <button
            type="button"
            onClick={() => setMode('pl')}
            className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
              mode === 'pl' ? 'stone-btn-ether' : ''
            }`}
          >
            Poder (PL)
          </button>
          <button
            type="button"
            onClick={() => setMode('orbs')}
            className={`stone-btn px-3 py-1.5 text-xs font-pixel ${
              mode === 'orbs' ? 'stone-btn-gold' : ''
            }`}
          >
            Orbs (◎)
          </button>
        </div>
      </div>

      <div className="stone-frame p-2 overflow-x-auto">
        <table className="w-full text-left text-base">
          <thead className="bg-black/60 font-pixel text-[10px] text-[#b5a78e]">
            <tr>
              <th className="px-4 py-2.5">#</th>
              <th className="px-4 py-2.5">Personagem</th>
              <th className="px-4 py-2.5">Geração</th>
              <th className="px-4 py-2.5">Região</th>
              <th className="px-4 py-2.5 text-right">PL</th>
              <th className="px-4 py-2.5 text-right">Orbs</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-black/50">
            {rows.length === 0 ? (
              <tr>
                <td colSpan={6} className="px-4 py-6 text-center text-[#9c8f77]">
                  Nenhum personagem vivo encontrado nesta seleção.
                </td>
              </tr>
            ) : (
              rows.map((row) => (
                <tr key={`${row.rank}-${row.name}`} className="hover:bg-white/5">
                  <td className="px-4 py-2.5 font-semibold text-amber-300">#{row.rank}</td>
                  <td className="px-4 py-2.5 font-semibold text-white">{row.name}</td>
                  <td className="px-4 py-2.5 text-[#d4c7ae]">Gen #{row.generation}</td>
                  <td className="px-4 py-2.5 text-[#d4c7ae]">{row.region}</td>
                  <td className="px-4 py-2.5 text-right font-semibold text-sky-300">
                    {row.pl.toLocaleString('pt-BR')}
                  </td>
                  <td className="px-4 py-2.5 text-right font-semibold text-amber-300">
                    {row.orbs.toLocaleString('pt-BR')} ◎
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
