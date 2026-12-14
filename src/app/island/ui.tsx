import type { ReactNode } from "react";

/** Botón redondo de la isla. Deshabilitado sigue visible y explica por qué (RF-CTRL). */
export function RoundButton(props: {
  label: string;
  disabledReason?: string;
  onClick: () => void;
  children: ReactNode;
  size?: "sm" | "md" | "lg";
}) {
  const { label, disabledReason, onClick, children, size = "md" } = props;
  const disabled = disabledReason !== undefined;
  const dims = size === "lg" ? "size-10" : size === "md" ? "size-8" : "size-7";
  return (
    <button
      type="button"
      onClick={(e) => {
        e.stopPropagation();
        if (!disabled) onClick();
      }}
      aria-label={disabled ? `${label}. ${disabledReason}` : label}
      aria-disabled={disabled}
      title={disabledReason ?? label}
      className={`island-btn grid ${dims} shrink-0 place-items-center rounded-full focus-visible:outline-2 focus-visible:outline-focus ${
        disabled ? "cursor-not-allowed text-fg/40" : "text-fg hover:bg-fg/15"
      } ${size === "lg" && !disabled ? "bg-fg/10" : ""}`}
    >
      {children}
    </button>
  );
}

export function Artwork({ url, size }: { url: string | null; size: number }) {
  return url ? (
    <img src={url} alt="" width={size} height={size} className="shrink-0 rounded-md object-cover" style={{ width: size, height: size }} />
  ) : (
    <span aria-hidden="true" className="grid shrink-0 place-items-center rounded-md bg-fg/10 text-fg-muted" style={{ width: size, height: size }}>
      <svg viewBox="0 0 24 24" fill="currentColor" style={{ width: size / 2, height: size / 2 }}>
        <path d="M10 17.5a3 3 0 1 1-2-2.83V5.6a1 1 0 0 1 .78-.98l9-2A1 1 0 0 1 19 3.6v11.9a3 3 0 1 1-2-2.83V7.27l-7 1.56z" />
      </svg>
    </span>
  );
}
