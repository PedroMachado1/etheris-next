import { useEffect, type ReactNode } from 'react';
import { X } from 'lucide-react';

interface ModalFrameProps {
  title: string;
  subtitle?: string;
  icon?: ReactNode;
  onClose: () => void;
  children: ReactNode;
  maxWidthClass?: string;
}

export function ModalFrame({
  title,
  subtitle,
  icon,
  onClose,
  children,
  maxWidthClass = 'max-w-5xl',
}: ModalFrameProps) {
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 backdrop-blur-[2px] p-2 sm:p-4"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className={`stone-frame w-full ${maxWidthClass} max-h-[92vh] flex flex-col overflow-hidden text-[#efe4cc]`}
      >
        <header className="flex items-center justify-between gap-3 px-4 py-3 border-b-2 border-[#0e1015] bg-[#191d26]">
          <div className="flex items-center gap-2.5 min-w-0">
            {icon && <div className="shrink-0 text-amber-300">{icon}</div>}
            <div className="min-w-0">
              <h2 className="font-pixel text-sm sm:text-base text-amber-200 truncate">{title}</h2>
              {subtitle && <p className="text-sm text-[#b9ab90] truncate">{subtitle}</p>}
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="stone-btn px-2.5 py-1.5 flex items-center gap-1 text-xs font-pixel"
            aria-label="Fechar janela"
          >
            <X className="w-4 h-4" />
            <span className="hidden sm:inline">ESC</span>
          </button>
        </header>

        <div className="flex-1 overflow-y-auto stone-scroll p-3 sm:p-4 space-y-4">
          {children}
        </div>
      </div>
    </div>
  );
}
