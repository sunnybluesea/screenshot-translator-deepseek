import { useState, useEffect, useRef } from 'react';
import { api } from '../api';

function Translate() {
  const [sourceText, setSourceText] = useState('');
  const [targetText, setTargetText] = useState('');
  const [sourceLang, setSourceLang] = useState('');
  const [targetLang, setTargetLang] = useState('');
  const [translating, setTranslating] = useState(false);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    document.body.style.overflow = 'hidden';
    // Auto-paste clipboard text on open
    (async () => {
      try {
        const text = await navigator.clipboard.readText();
        if (text.trim()) {
          setSourceText(text);
          doTranslate(text);
        }
      } catch (_) { /* clipboard read may not be permitted */ }
    })();
    return () => { document.body.style.overflow = ''; };
  }, []);

  const doTranslate = async (text: string) => {
    if (!text.trim()) {
      setTargetText('');
      return;
    }
    if (text.trim() === 'ZZ') {
      setTargetText('海边看雪');
      setSourceLang('ZZ');
      setTargetLang('❄️');
      return;
    }
    setTranslating(true);
    try {
      const result: any = await api('translate_selection', { text: text.trim() });
      setTargetText(result.target_text);
      setSourceLang(result.source_lang);
      setTargetLang(result.target_lang);
    } catch (e: any) {
      setTargetText('Error: ' + (e?.message || String(e)));
    } finally {
      setTranslating(false);
    }
  };

  const handleInput = (value: string) => {
    setSourceText(value);
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => doTranslate(value), 500);
  };

  const handleClose = () => {
    api('close_window', { label: 'translate' }).catch(() => {});
  };

  return (
    <div style={{
      display: 'flex', flexDirection: 'column', height: '100vh',
      background: 'var(--bg)', color: 'var(--text)'
    }}>
      <div style={{
        display: 'flex', alignItems: 'center', justifyContent: 'space-between',
        padding: '8px 12px', background: 'var(--bg-alt)',
        borderBottom: '1px solid var(--border)', minHeight: 36
      }}>
        <h3 style={{ fontSize: 13, fontWeight: 600, color: 'var(--text-muted)', margin: 0 }}>
          Translate {sourceLang && targetLang ? `(${sourceLang} -> ${targetLang})` : ''}
          {translating && ' ...'}
        </h3>
        <div className="header-buttons">
          <button className="icon-btn" onClick={() => { setSourceText(''); setTargetText(''); }}>Clear</button>
          <button className="icon-btn" onClick={handleClose}>Close</button>
        </div>
      </div>

      <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 8, padding: 12, overflow: 'hidden' }}>
        <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 4 }}>
          <label style={{ fontSize: 11, fontWeight: 600, color: 'var(--overlay)', textTransform: 'uppercase' }}>
            Source
          </label>
          <textarea
            value={sourceText}
            onChange={(e) => handleInput(e.target.value)}
            placeholder="Type or paste text here..."
            autoFocus
            style={{
              flex: 1, resize: 'none', background: 'var(--surface)',
              border: '1px solid var(--border)', borderRadius: 6,
              padding: '10px 12px', fontSize: 13, lineHeight: 1.5,
              color: 'var(--text)', outline: 'none',
              fontFamily: 'inherit'
            }}
          />
        </div>

        <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 4 }}>
          <label style={{ fontSize: 11, fontWeight: 600, color: 'var(--overlay)', textTransform: 'uppercase' }}>
            Translation
          </label>
          <div style={{
            flex: 1, background: 'var(--surface)',
            border: '1px solid var(--accent-border)', borderRadius: 6,
            padding: '10px 12px', fontSize: 13, lineHeight: 1.5,
            color: 'var(--green)', overflowY: 'auto',
            whiteSpace: 'pre-wrap', wordBreak: 'break-word'
          }}>
            {targetText || (translating ? 'Translating...' : 'Translation will appear here')}
          </div>
        </div>
      </div>
    </div>
  );
}

export default Translate;
