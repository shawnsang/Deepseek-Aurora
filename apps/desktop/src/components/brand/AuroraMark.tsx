import type { CSSProperties } from "react";
import { AURORA_MARK_PATH } from "./auroraMarkPath";

interface AuroraMarkProps {
  size?: number | string;
  /** "gradient" (default) or "currentColor" for monochrome */
  variant?: "gradient" | "mono";
  className?: string;
  style?: CSSProperties;
  title?: string;
}

/**
 * The Aurora mark — single bezier outline (Luminous Meridian).
 * Renders as inline SVG so it can be styled with currentColor in
 * monochrome contexts (settings, tray, lockups).
 */
export function AuroraMark({
  size = 56,
  variant = "gradient",
  className,
  style,
  title,
}: AuroraMarkProps) {
  const fill = variant === "gradient" ? "url(#aurora-grad)" : "currentColor";
  const gradId = `aurora-grad-${Math.random().toString(36).slice(2, 8)}`;
  return (
    <svg
      viewBox="0 0 1024 1024"
      width={size}
      height={size}
      className={className}
      style={style}
      role={title ? "img" : "presentation"}
      aria-label={title}
    >
      {variant === "gradient" && (
        <defs>
          <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor="#A7C9B8" />
            <stop offset="35%" stopColor="#6E94A2" />
            <stop offset="65%" stopColor="#2E5670" />
            <stop offset="100%" stopColor="#0F2847" />
          </linearGradient>
        </defs>
      )}
      <path d={AURORA_MARK_PATH} fill={fill} />
    </svg>
  );
}

export default AuroraMark;