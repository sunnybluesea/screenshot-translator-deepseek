import { useState, useEffect } from 'react';
import { api } from '../api';

interface HistoryEntry {
  id: number;
  source_text: string;
  target_text: string;
  source_lang: string;
  target_lang: string;
  mode: string;
  image_b64: string | null;
  created_at: string;
}

function Popup() {
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [idx, setIdx] = useState(0);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadHistory();
  }, []);

  const loadHistory = async () => {
    try {
      const items = await api<HistoryEntry[]>('get_history', { limit: 50, offset: 0 });
      setEntries(items);
      setIdx(0); // show latest entry
    } catch (e) {
      console.error('Failed to load history:', e);
    } finally {
      setLoading(false);
    }
  };

  const entry = entries.length > 0 ? entries[idx] : null;

  const handleCopy = () => {
    if (entry) navigator.clipboard.writeText(entry.target_text).catch(console.error);
  };

  const handleClose = () => {
    api('close_window', { label: 'popup' }).catch(() => {});
  };

  const handlePrev = () => {
    if (idx > 0) setIdx(idx - 1);
  };

  const handleNext = () => {
    if (idx < entries.length - 1) setIdx(idx + 1);
  };

  return (
    <div className="popup-container">
      <div className="popup-header">
        <h3>
          Translation Result
          {entry && ` (${entry.source_lang} -> ${entry.target_lang})`}
          {entry && ` - ${entry.mode === 'screenshot' ? 'Screenshot' : 'Selection'}`}
        </h3>
        <div className="header-buttons">
          <button className="icon-btn" onClick={handleCopy} title="Copy translation">
            Copy
          </button>
          <button className="icon-btn" onClick={handleClose} title="Close">
            Close
          </button>
        </div>
      </div>

      <div className="popup-body">
        {loading ? (
          <div style={{ textAlign: 'center', padding: 40, color: 'var(--text-muted)' }}>
            Loading...
          </div>
        ) : (
          <>
            <div className="text-section">
              <label>Source Text</label>
              <div className="text-box">{entry?.source_text || 'No source text'}</div>
            </div>
            <div className="text-section">
              <label>Translation</label>
              <div className="text-box target">{entry?.target_text || 'No translation'}</div>
            </div>
          </>
        )}
      </div>

      <div className="popup-footer">
        <button className="nav-btn" onClick={handlePrev} disabled={idx <= 0}>
          Prev
        </button>
        <span className="page-indicator">
          {entries.length > 0 ? `${idx + 1} / ${entries.length}` : 'No history'}
        </span>
        <button className="nav-btn" onClick={handleNext} disabled={idx >= entries.length - 1}>
          Next
        </button>
      </div>
    </div>
  );
}

export default Popup;
