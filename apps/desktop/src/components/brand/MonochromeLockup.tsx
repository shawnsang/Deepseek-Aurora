import type { CSSProperties } from "react";
import { AuroraMark } from "./AuroraMark";
import type { LockupTone } from "./Lockup";

interface MonochromeLockupProps {
  tone?: LockupTone;
  /** Inline background to paint the lockup against (defaults to cream). */
  background?: string;
  /** If true, renders the mark with a solid fill matching `tone`. */
  markSize?: number;
  className?: string;
  style?: CSSProperties;
}

const TONE_COLOR: Record<LockupTone, string> = {
  navy: "var(--aurora-deep)",
  cream: "var(--aurora-cream)",
  glacial: "var(--aurora-glacial)",
};

/**
 * Single-color lockup — used in dark contexts (tray, installer banner,
 * monochrome print). The mark is a flat fill in the tone color; no
 * gradient. The background paints behind everything so the lockup
 * reads against any surface.
 */
export function MonochromeLockup({
  tone = "navy",
  background = "var(--aurora-cream)",
  markSize = 40,
  className,
  style,
}: MonochromeLockupProps) {
  return (
    <div
      className={["lockup", `lockup--${tone}`, className].filter(Boolean).join(" ")}
      style={{
        background,
        padding: "16px 20px",
        borderRadius: 12,
        ...style,
      }}
    >
      <AuroraMark
        variant="mono"
        size={markSize}
        style={{ color: TONE_COLOR[tone] }}
      />
      <div>
        <div
          className="lockup__word"
          style={{ color: TONE_COLOR[tone], fontSize: markSize * 0.72 }}
        >
          Aurora · 极光
        </div>
        <div
          className="lockup__sub"
          style={{ color: TONE_COLOR[tone], opacity: 0.6 }}
        >
          DeepSeek Harness Studio
        </div>
      </div>
    </div>
  );
}

export default MonochromeLockup;