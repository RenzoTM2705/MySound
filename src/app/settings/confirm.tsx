// Modal de confirmación propia, en lugar de window.confirm().
// Usa <dialog> con showModal(): foco atrapado, Esc cancela y el fondo queda inerte.

import { type ReactElement, useCallback, useEffect, useRef, useState } from "react";
import { button } from "./controls";

export type ConfirmOptions = {
  message: string;
  /** Texto del botón que confirma (p. ej. «Eliminar»). */
  confirmLabel: string;
  cancelLabel: string;
  /** Acción destructiva: el botón de confirmar se pinta en rojo. */
  danger?: boolean;
};

type Pending = ConfirmOptions & { resolve: (ok: boolean) => void };

/** Devuelve `confirm(opts)` (promesa con la respuesta) y el elemento de la modal que hay que renderizar. */
export function useConfirm(): [(opts: ConfirmOptions) => Promise<boolean>, ReactElement | null] {
  const [pending, setPending] = useState<Pending | null>(null);

  const confirm = useCallback(
    (opts: ConfirmOptions) => new Promise<boolean>((resolve) => setPending({ ...opts, resolve })),
    [],
  );

  const close = useCallback(
    (ok: boolean) => {
      pending?.resolve(ok);
      setPending(null);
    },
    [pending],
  );

  return [confirm, pending ? <ConfirmDialog {...pending} onClose={close} /> : null];
}

function ConfirmDialog(props: ConfirmOptions & { onClose: (ok: boolean) => void }) {
  const ref = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = ref.current;
    if (dialog && !dialog.open) dialog.showModal();
  }, []);

  const confirmClass = props.danger
    ? "rounded-md border border-red-700 bg-red-600 px-3 py-2 text-sm font-medium text-white hover:bg-red-700 focus-visible:outline-2"
    : "rounded-md border border-neutral-900 bg-neutral-900 px-3 py-2 text-sm font-medium text-white hover:bg-neutral-700 focus-visible:outline-2 dark:border-neutral-100 dark:bg-neutral-100 dark:text-neutral-900 dark:hover:bg-neutral-300";

  return (
    <dialog
      ref={ref}
      aria-labelledby="confirm-message"
      // Esc dispara "cancel": se resuelve como "no".
      onCancel={(e) => {
        e.preventDefault();
        props.onClose(false);
      }}
      // Clic en el fondo (fuera del contenido) = cancelar.
      onClick={(e) => {
        if (e.target === e.currentTarget) props.onClose(false);
      }}
      className="m-auto w-[min(26rem,calc(100vw-2rem))] rounded-lg border border-neutral-300 bg-white p-0 text-neutral-900 shadow-xl backdrop:bg-black/40 dark:border-neutral-700 dark:bg-neutral-800 dark:text-neutral-100"
    >
      <div className="p-5">
        <p id="confirm-message" className="text-sm leading-relaxed">
          {props.message}
        </p>
        <div className="mt-5 flex justify-end gap-2">
          {/* autoFocus en «Cancelar»: Intro por accidente no borra nada. */}
          <button type="button" autoFocus className={button} onClick={() => props.onClose(false)}>
            {props.cancelLabel}
          </button>
          <button type="button" className={confirmClass} onClick={() => props.onClose(true)}>
            {props.confirmLabel}
          </button>
        </div>
      </div>
    </dialog>
  );
}
