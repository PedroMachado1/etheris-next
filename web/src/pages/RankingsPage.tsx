import { useEffect, useState } from 'react';
import { Trophy, ArrowLeft } from 'lucide-react';
import { api } from '../api/client';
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
    api
      .get<RankingsResponse>(`/api/rankings?region=${encodeURIComponent(region)}`)
      .then((res) => {
        if (active) setData(res);
      })
      .catch(onError);
    return () => {
      active = false;
    };
  }, [region]);

  const rows = mode === 'pl' ? (data?.pl_ranking ?? []) : (data?.orbs_ranking ?? []);

  return (
    <div className="space-y-6">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3">
          {showBackToLogin && onBack && (
            <button
              type="button"
              onClick={onBack}
              className="rounded-lg bg-slate-800 hover:bg-slate-700 p-2 text-slate-300 cursor-pointer"
            >
              <ArrowLeft className="w-4 h-4" />
            </button>
          )}
          <div>
            <h2 className="text-lg font-semibold text-white flex items-center gap-2">
              <Trophy className="w-4 h-4 text-amber-400" />
              Rankings de Aventureiros Vivos
            </h2>
            <p className="text-xs text-slate-400">
              Personagens caídos saem automaticamente dos rankings ativos.
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <select
            value={region}
            onChange={(e) => setRegion(e.target.value)}
            className="rounded-xl bg-slate-950 border border-slate-700 px-3 py-2 text-xs text-white"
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
            className={`rounded-xl px-3 py-2 text-xs font-semibold cursor-pointer ${
              mode === 'pl' ? 'bg-indigo-600 text-white' : 'bg-slate-800 text-slate-300'
            }`}
          >
            Poder (PL)
          </button>
          <button
            type="button"
            onClick={() => setMode('orbs')}
            className={`rounded-xl px-3 py-2 text-xs font-semibold cursor-pointer ${
              mode === 'orbs' ? 'bg-amber-600 text-white' : 'bg-slate-800 text-slate-300'
            }`}
          >
            Orbs (◎)
          </button>
        </div>
      </div>

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 overflow-hidden">
        <table className="w-full text-left text-xs">
          <thead className="bg-slate-950/80 text-slate-400 uppercase tracking-wider">
            <tr>
              <th className="px-4 py-3">#</th>
              <th className="px-4 py-3">Personagem</th>
              <th className="px-4 py-3">Geração</th>
              <th className="px-4 py-3">Região</th>
              <th className="px-4 py-3 text-right">PL</th>
              <th className="px-4 py-3 text-right">Orbs</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-800/70">
            {rows.length === 0 ? (
              <tr>
                <td colSpan={6} className="px-4 py-6 text-center text-slate-500">
                  Nenhum personagem vivo encontrado nesta seleção.
                </td>
              </tr>
            ) : (
              rows.map((row) => (
                <tr key={`${row.rank}-${row.name}`} className="hover:bg-slate-800/30">
                  <td className="px-4 py-3 font-semibold text-amber-300">#{row.rank}</td>
                  <td className="px-4 py-3 font-medium text-white">{row.name}</td>
                  <td className="px-4 py-3 text-slate-300">Gen #{row.generation}</td>
                  <td className="px-4 py-3 text-slate-300">{row.region}</td>
                  <td className="px-4 py-3 text-right font-semibold text-indigo-300">
                    {row.pl.toLocaleString('pt-BR')}
                  </td>
                  <td className="px-4 py-3 text-right font-semibold text-amber-300">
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
