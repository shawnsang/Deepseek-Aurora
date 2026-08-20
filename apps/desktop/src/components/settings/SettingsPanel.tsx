import { Lockup } from "../brand/Lockup";
import { MonochromeLockup } from "../brand/MonochromeLockup";

/**
 * Settings panel — for M2 this is a visual demonstration of the
 * brand assets (lockups, monochrome lockups). M3 will add real
 * preference toggles, language picker, plugin center shortcut.
 */
export function SettingsPanel() {
  return (
    <div className="settings">
      <h1 className="settings__title">设置</h1>

      <div className="settings__group">
        <div className="settings__group-label">外观</div>
        <div className="settings__group-value">浅色（极光奶油）</div>
      </div>

      <div className="settings__group">
        <div className="settings__group-label">界面语言</div>
        <div className="settings__group-value">中文（简体） · English</div>
      </div>

      <div className="settings__group">
        <div className="settings__group-label">品牌资产 · 渐变 lockup</div>
        <Lockup markHeight={36} withSub tone="navy" />
      </div>

      <div className="settings__lockup-row">
        <div className="settings__lockup-label">深底 · Navy</div>
        <MonochromeLockup tone="navy" background="var(--aurora-cream)" />
      </div>
      <div className="settings__lockup-row">
        <div className="settings__lockup-label">深底 · Cream</div>
        <MonochromeLockup tone="cream" background="var(--aurora-deep)" />
      </div>
      <div className="settings__lockup-row">
        <div className="settings__lockup-label">深底 · Glacial</div>
        <MonochromeLockup tone="glacial" background="var(--aurora-deep)" />
      </div>

      <div className="settings__group">
        <div className="settings__group-label">关于</div>
        <div className="settings__group-value">
          Aurora 0.2.0 · M2 · DeepSeek Harness sidecar
        </div>
      </div>
    </div>
  );
}

export default SettingsPanel;