import { useCallback, useEffect, useRef, useState } from 'react';
import { gameApi, setApiConflictListener } from '../api/client';
import type { CockpitResponse, StateStreamEventPayload } from '../api/types';

export type SyncTransportStatus = 'sse' | 'polling' | 'syncing' | 'conflict' | 'offline';

interface UseCockpitSyncOptions {
  enabled: boolean;
  onCockpitUpdate: (cockpit: CockpitResponse) => void;
  onSyncError?: (err: unknown) => void;
}

export function useCockpitSync({
  enabled,
  onCockpitUpdate,
  onSyncError,
}: UseCockpitSyncOptions) {
  const [status, setStatus] = useState<SyncTransportStatus>('offline');
  const [lastSyncedAt, setLastSyncedAt] = useState<string | null>(null);
  const lastVersionRef = useRef<number | null>(null);
  const inFlightRef = useRef(false);

  const refreshCockpit = useCallback(
    async (reason: 'manual' | 'sse' | 'poll' | 'conflict' = 'manual') => {
      if (!enabled || inFlightRef.current) return null;
      inFlightRef.current = true;
      if (reason === 'conflict') {
        setStatus('conflict');
      } else {
        setStatus((prev) => (prev === 'sse' ? 'sse' : 'syncing'));
      }

      try {
        const next = await gameApi.getCockpit();
        lastVersionRef.current = next.character?.version ?? null;
        setLastSyncedAt(new Date().toISOString());
        onCockpitUpdate(next);
        setStatus((prev) => (prev === 'sse' ? 'sse' : 'polling'));
        return next;
      } catch (err) {
        setStatus('offline');
        onSyncError?.(err);
        return null;
      } finally {
        inFlightRef.current = false;
      }
    },
    [enabled, onCockpitUpdate, onSyncError],
  );

  useEffect(() => {
    if (!enabled) {
      setStatus('offline');
      setApiConflictListener(null);
      return;
    }

    setApiConflictListener(() => {
      void refreshCockpit('conflict');
    });

    let cancelled = false;
    let pollTimer: number | null = null;
    let eventSource: EventSource | null = null;

    const startPolling = () => {
      if (pollTimer !== null) return;
      setStatus('polling');
      pollTimer = window.setInterval(() => {
        if (!cancelled) {
          void refreshCockpit('poll');
        }
      }, 5000);
    };

    const stopPolling = () => {
      if (pollTimer !== null) {
        window.clearInterval(pollTimer);
        pollTimer = null;
      }
    };

    if (typeof EventSource !== 'undefined') {
      try {
        eventSource = new EventSource('/api/state/stream', { withCredentials: true });
        eventSource.onopen = () => {
          if (cancelled) return;
          stopPolling();
          setStatus('sse');
        };
        eventSource.addEventListener('state_update', (ev) => {
          if (cancelled) return;
          try {
            const payload = JSON.parse((ev as MessageEvent).data) as StateStreamEventPayload;
            if (
              lastVersionRef.current === null ||
              payload.version !== lastVersionRef.current
            ) {
              void refreshCockpit('sse');
            } else {
              setLastSyncedAt(payload.timestamp || new Date().toISOString());
            }
          } catch {
            void refreshCockpit('sse');
          }
        });
        eventSource.onmessage = () => {
          if (!cancelled) {
            void refreshCockpit('sse');
          }
        };
        eventSource.onerror = () => {
          if (cancelled) return;
          startPolling();
        };
      } catch {
        startPolling();
      }
    } else {
      startPolling();
    }

    return () => {
      cancelled = true;
      setApiConflictListener(null);
      stopPolling();
      eventSource?.close();
    };
  }, [enabled, refreshCockpit]);

  const recordCockpitVersion = useCallback((cockpit: CockpitResponse) => {
    lastVersionRef.current = cockpit.character?.version ?? null;
    setLastSyncedAt(new Date().toISOString());
  }, []);

  return {
    syncStatus: status,
    lastSyncedAt,
    refreshCockpit,
    recordCockpitVersion,
  };
}
