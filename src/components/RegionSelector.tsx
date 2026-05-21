import { useState, useEffect, useCallback, useRef, useMemo } from 'react';
import { api } from '../api';

interface Selection {
  startX: number;
  startY: number;
  endX: number;
  endY: number;
}

const BASE = window.location.origin;

function RegionSelector() {
  const mountCount = parseInt(sessionStorage.getItem('rc') || '0') + 1;
  sessionStorage.setItem('rc', String(mountCount));

  const containerRef = useRef<HTMLDivElement>(null);
  const imgSize = useRef<{ w: number; h: number }>({ w: 0, h: 0 });
  const [selecting, setSelecting] = useState(false);
  const [selection, setSelection] = useState<Selection | null>(null);
  const [translating, setTranslating] = useState(false);

  const ts = useMemo(() => Date.now(), []);
  const imgUrl = `${BASE}/captured_image.png?t=${ts}`;

  useEffect(() => {
    document.body.style.overflow = 'hidden';
    document.body.style.background = '#000';
    return () => {
      document.body.style.overflow = '';
      document.body.style.background = '';
    };
  }, []);

  const closeWindow = () => {
    api('close_window', { label: 'region-selector' }).catch(() => {});
  };

  const handleMouseDown = useCallback((e: React.MouseEvent) => {
    setSelecting(true);
    setSelection({ startX: e.clientX, startY: e.clientY, endX: e.clientX, endY: e.clientY });
  }, []);

  const handleMouseMove = useCallback(
    (e: React.MouseEvent) => {
      if (!selecting || !selection) return;
      setSelection({ ...selection, endX: e.clientX, endY: e.clientY });
    },
    [selecting, selection]
  );

  const handleMouseUp = useCallback(async () => {
    if (!selection) return;
    setSelecting(false);

    const container = containerRef.current;
    if (!container) return;

    const rect = container.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return;

    const { w: imgW, h: imgH } = imgSize.current;
    if (imgW === 0 || imgH === 0) return;

    const scaleX = imgW / rect.width;
    const scaleY = imgH / rect.height;

    const x = Math.round((Math.min(selection.startX, selection.endX) - rect.left) * scaleX);
    const y = Math.round((Math.min(selection.startY, selection.endY) - rect.top) * scaleY);
    const width = Math.round(Math.abs(selection.endX - selection.startX) * scaleX);
    const height = Math.round(Math.abs(selection.endY - selection.startY) * scaleY);

    if (width < 10 || height < 10) {
      await closeWindow();
      return;
    }

    setTranslating(true);
    try {
      const result: any = await api('translate_screenshot', { x, y, width, height });
      if (result.source_text) {
        try { await navigator.clipboard.writeText(result.source_text); } catch (_) {}
      }
      await api('open_translate_window');
      await closeWindow();
    } catch (e: any) {
      const vw = window.innerWidth;
      const vh = window.innerHeight;
      const sx = imgW / vw;
      const sy = imgH / vh;
      alert(`Translation failed: ${e?.toString() || 'unknown error'}\nImage: ${imgW}x${imgH} View: ${vw}x${vh} Scale: ${sx.toFixed(3)}x${sy.toFixed(3)}\nImgRect: ${rect.width.toFixed(0)}x${rect.height.toFixed(0)} at (${rect.left.toFixed(0)},${rect.top.toFixed(0)})\nCrop: ${x},${y} ${width}x${height}`);
      setTranslating(false);
      await closeWindow();
    }
  }, [selection]);

  const handleKeyDown = useCallback(
    async (e: React.KeyboardEvent) => {
      if (e.key === 'Escape') await closeWindow();
    },
    []
  );

  const selectionStyle = selection
    ? {
        left: Math.min(selection.startX, selection.endX),
        top: Math.min(selection.startY, selection.endY),
        width: Math.abs(selection.endX - selection.startX),
        height: Math.abs(selection.endY - selection.startY),
      }
    : null;

  return (
    <div
      ref={(el) => { containerRef.current = el; el?.focus(); }}
      className="region-overlay"
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      onKeyDown={handleKeyDown}
      tabIndex={0}
      style={{
        position: 'fixed', top: 0, left: 0, width: '100vw', height: '100vh',
        outline: 'none', backgroundColor: '#000',
        backgroundImage: `url(${imgUrl})`,
        backgroundSize: '100% 100%',
        backgroundRepeat: 'no-repeat',
      }}
    >
      {/* Hidden img — only used to read natural dimensions for coordinate mapping.
          Same URL as CSS background, so browser serves it from cache instantly. */}
      <img
        src={imgUrl}
        alt=""
        onLoad={(e) => {
          const img = e.currentTarget;
          imgSize.current = { w: img.naturalWidth, h: img.naturalHeight };
        }}
        style={{ position: 'absolute', top: 0, left: 0, width: '100vw', height: '100vh', objectFit: 'fill', opacity: 0, pointerEvents: 'none' }}
      />
      <div className="region-hint">Drag to select region &middot; ESC to cancel &middot; M{mountCount}</div>
      {selectionStyle && <div className="region-selection" style={selectionStyle} />}
      {translating && (
        <div className="loading-overlay"><div className="loading-box">Translating...</div></div>
      )}
    </div>
  );
}

export default RegionSelector;
