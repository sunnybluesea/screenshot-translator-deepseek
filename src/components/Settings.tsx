import { useState, useEffect } from 'react';
import { api } from '../api';

const LANGUAGES = [
  'Chinese',
  'English',
  'Japanese',
  'Korean',
  'French',
  'German',
  'Spanish',
  'Portuguese',
  'Russian',
  'Italian',
  'Arabic',
  'Thai',
  'Vietnamese',
  'Indonesian',
];

function Settings() {
  const [apiKey, setApiKey] = useState('');
  const [targetLang, setTargetLang] = useState('Chinese');
  const [screenshotHotkey, setScreenshotHotkey] = useState('Ctrl+X');
  const [selectionHotkey, setSelectionHotkey] = useState('Ctrl+H');
  const [historyLimit, setHistoryLimit] = useState(50);
  const [toast, setToast] = useState('');
  const [existingKey, setExistingKey] = useState('');

  useEffect(() => {
    loadSettings();
    loadApiKey();
  }, []);

  const loadSettings = async () => {
    try {
      const settings: any = await api('load_settings');
      setTargetLang(settings.target_lang);
      setScreenshotHotkey(settings.screenshot_hotkey);
      setSelectionHotkey(settings.selection_hotkey);
      setHistoryLimit(settings.history_limit);
    } catch (e) {
      console.error('Failed to load settings:', e);
    }
  };

  const loadApiKey = async () => {
    try {
      const key: string = await api('get_api_key');
      if (key && key.length > 0) {
        setExistingKey(key);
        setApiKey(key);
      }
    } catch {
      // no key saved
    }
  };

  const handleSave = async () => {
    try {
      const settings = {
        target_lang: targetLang,
        screenshot_hotkey: screenshotHotkey,
        selection_hotkey: selectionHotkey,
        history_limit: historyLimit,
      };
      await api('save_settings', settings);

      if (apiKey && apiKey !== existingKey) {
        await api('set_api_key', { api_key: apiKey });
        setExistingKey(apiKey);
      }

      setToast('Saved!');
      setTimeout(() => setToast(''), 2000);
    } catch (e: any) {
      setToast('Save failed: ' + (e?.toString() || 'unknown error'));
      setTimeout(() => setToast(''), 3000);
    }
  };

  const handleClose = () => {
    api('close_window', { label: 'settings' }).catch(() => {});
  };

  return (
    <div className="settings-container">
      <div className="settings-header">
        <h2>Settings</h2>
        <button className="icon-btn" onClick={handleClose}>
          Close
        </button>
      </div>

      <div className="settings-body">
        <div className="settings-group">
          <label>DeepSeek API Key</label>
          <input
            type="password"
            value={apiKey}
            onChange={(e) => setApiKey(e.target.value)}
            placeholder="sk-..."
          />
        </div>

        <div className="settings-group">
          <label>Target Language</label>
          <select value={targetLang} onChange={(e) => setTargetLang(e.target.value)}>
            {LANGUAGES.map((lang) => (
              <option key={lang} value={lang}>
                {lang}
              </option>
            ))}
          </select>
        </div>

        <div className="settings-group">
          <label>Screenshot Hotkey</label>
          <input
            type="text"
            value={screenshotHotkey}
            onChange={(e) => setScreenshotHotkey(e.target.value)}
            placeholder="Ctrl+X"
          />
        </div>

        <div className="settings-group">
          <label>Selection Hotkey</label>
          <input
            type="text"
            value={selectionHotkey}
            onChange={(e) => setSelectionHotkey(e.target.value)}
            placeholder="Ctrl+H"
          />
        </div>

        <div className="settings-group">
          <label>History Limit (10-500)</label>
          <input
            type="number"
            min={10}
            max={500}
            value={historyLimit}
            onChange={(e) => setHistoryLimit(Number(e.target.value))}
          />
        </div>
      </div>

      <div className="settings-footer">
        <button className="btn primary" onClick={handleSave}>
          Save
        </button>
      </div>

      {toast && <div className="toast">{toast}</div>}
    </div>
  );
}

export default Settings;
