import type { CSSProperties } from "react";
import { AuroraMark } from "./AuroraMark";

export type LockupTone = "navy" | "cream" | "glacial";

interface LockupProps {
  /** Pixel height for the mark (the wordmark auto-scales). */
  markHeight?: number;
  /** Two-line display (mark + 极光 + tagline). */
  withSub?: boolean;
  tone?: LockupTone;
  className?: string;
  style?: CSSProperties;
}

/**
 * Aurora lockup — the mark sits left of the wordmark "极光 Aurora".
 * The wordmark uses an English serif (Instrument Serif) for "Aurora"
 * and the CJK glyphs use the system CJK stack. No text-as-image; all
 * live text.
 */
export function Lockup({
  markHeight = 32,
  withSub = false,
  tone = "navy",
  className,
  style,
}: LockupProps) {
  const wordFs = Math.round(markHeight * 0.78);
  return (
    <div
      className={["lockup", `lockup--${tone}`, className].filter(Boolean).join(" ")}
      style={
        {
          ...style,
          "--lockup-mark-h": `${markHeight}px`,
          "--lockup-word-fs": `${wordFs}px`,
        } as CSSProperties
      }
    >
      <AuroraMark
        variant={tone === "navy" ? "gradient" : "mono"}
        size={markHeight}
        className="lockup__mark"
        title="Aurora"
      />
      <div>
        <div className="lockup__word">
          Aurora · <span style={{ fontFamily: "var(--aurora-font-serif)" }}>极光</span>
        </div>
        {withSub && <div className="lockup__sub">极光 · Aurora</div>}
      </div>
    </div>
  );
}

export default Lockup;