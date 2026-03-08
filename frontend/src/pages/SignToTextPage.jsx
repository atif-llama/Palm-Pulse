import { useState, useRef, useEffect, useCallback } from 'react'

const FRAME_MS = 100 // poll every 100ms (~10fps)

async function postFrame(b64) {
    const r = await fetch('/api/asl/frame', {
        method: 'POST', credentials: 'include',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ frame: b64 }),
    })
    return r.json()
}

async function sendControl(cmd) {
    const r = await fetch('/api/asl/control', {
        method: 'POST', credentials: 'include',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ cmd }),
    })
    return r.json()
}

export default function SignToTextPage() {
    const videoRef = useRef(null)
    const canvasRef = useRef(null)
    const frameTimerRef = useRef(null)
    const busyRef = useRef(false)

    const [stream, setStream] = useState(null)
    const [cameraActive, setCameraActive] = useState(false)
    const [serverOk, setServerOk] = useState(false)
    const [error, setError] = useState(null)

    const [label, setLabel] = useState('')
    const [confidence, setConfidence] = useState(0)
    const [pending, setPending] = useState('')
    const [pendingPct, setPendingPct] = useState(0)
    const [word, setWord] = useState('')
    const [sentence, setSentence] = useState([])
    const [suggestions, setSuggestions] = useState([])
    const [cooldown, setCooldown] = useState(false)

    const fullText = [...sentence, word].filter(Boolean).join(' ')

    const applyState = (d) => {
        setLabel(d.label || '')
        setConfidence(d.confidence || 0)
        setPending(d.pending || '')
        setPendingPct(d.pending_pct || 0)
        setWord(d.word || '')
        setSentence(d.sentence || [])
        setSuggestions(d.suggestions || [])
        setCooldown(d.cooldown || false)
    }

    // Check server health on mount
    useEffect(() => {
        fetch('/api/asl/health')
            .then(r => r.json())
            .then(() => { setServerOk(true); setError(null) })
            .catch(() => setError('ASL server not running. Start it with: uvicorn asl_server:app --port 8765'))
    }, [])

    const startCamera = useCallback(async () => {
        try {
            setError(null)
            const mediaStream = await navigator.mediaDevices.getUserMedia({
                video: { facingMode: 'user', width: 640, height: 480 }, audio: false,
            })
            videoRef.current.srcObject = mediaStream
            setStream(mediaStream)
            setCameraActive(true)
        } catch {
            setError('Camera access denied.')
        }
    }, [])

    const stopCamera = useCallback(() => {
        clearInterval(frameTimerRef.current)
        stream?.getTracks().forEach(t => t.stop())
        if (videoRef.current) videoRef.current.srcObject = null
        setStream(null)
        setCameraActive(false)
        setLabel(''); setWord(''); setSentence([])
    }, [stream])

    // Send frames while camera is active
    useEffect(() => {
        if (!cameraActive) return
        const video = videoRef.current
        const canvas = canvasRef.current
        const ctx = canvas.getContext('2d')

        frameTimerRef.current = setInterval(async () => {
            if (busyRef.current || !video || video.readyState < 2) return
            busyRef.current = true
            try {
                canvas.width = 320; canvas.height = 240
                ctx.drawImage(video, 0, 0, 320, 240)
                const b64 = canvas.toDataURL('image/jpeg', 0.7).split(',')[1]
                const d = await postFrame(b64)
                applyState(d)
                if (!serverOk) setServerOk(true)
            } catch {
                setError('Lost connection to ASL server.')
                setServerOk(false)
            } finally {
                busyRef.current = false
            }
        }, FRAME_MS)

        return () => clearInterval(frameTimerRef.current)
    }, [cameraActive, serverOk])

    useEffect(() => {
        return () => {
            clearInterval(frameTimerRef.current)
            stream?.getTracks().forEach(t => t.stop())
        }
    }, [stream])

    const handleControl = async (cmd) => {
        const d = await sendControl(cmd)
        applyState(d)
    }

    const pickSuggestion = async (s) => {
        setSentence(prev => [...prev, s.toUpperCase()])
        const d = await sendControl('clear')
        applyState(d)
    }

    const copyTranslation = () => {
        if (fullText) navigator.clipboard.writeText(fullText).catch(() => {})
    }

    return (
        <div className="translate-page" id="sign-to-text-page">
            <div className="translate-page__header">
                <div className="translate-page__icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                        <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
                        <circle cx="12" cy="13" r="4" />
                    </svg>
                </div>
                <h1 className="translate-page__title">Sign to Text</h1>
                <p className="translate-page__subtitle">Spell ASL letters with your webcam and build words in real-time</p>
            </div>

            <div className="translate-container translate-container--sign">

                {/* ═══ CAMERA PANEL ═══ */}
                <div className="translate-panel translate-panel--camera">
                    <div className="translate-panel__header">
                        <label className="translate-panel__label">Camera Feed</label>
                        <div className="translate-panel__controls">
                            <span style={{
                                fontSize: '0.72rem', padding: '2px 10px', borderRadius: '999px',
                                background: serverOk ? 'rgba(46,204,113,0.15)' : 'rgba(180,60,60,0.12)',
                                color: serverOk ? '#2ecc71' : '#e05555',
                                border: `1px solid ${serverOk ? '#2ecc7140' : '#e0555540'}`,
                                marginRight: 8,
                            }}>
                                {serverOk ? '● Model Live' : '○ Server Offline'}
                            </span>
                            {!cameraActive
                                ? <button className="btn btn--primary" onClick={startCamera}>▶ Start Camera</button>
                                : <button className="btn btn--danger" onClick={stopCamera}>■ Stop</button>
                            }
                        </div>
                    </div>

                    <div className="translate-panel__body translate-panel__body--camera">
                        {error && (
                            <div className="translate-panel__error">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="18" height="18">
                                    <circle cx="12" cy="12" r="10"/><line x1="15" y1="9" x2="9" y2="15"/><line x1="9" y1="9" x2="15" y2="15"/>
                                </svg>
                                {error}
                            </div>
                        )}

                        {/* Video + overlays */}
                        <div className="camera-viewport" style={{ position: 'relative' }}>
                            <video ref={videoRef} autoPlay playsInline muted
                                className={`camera-viewport__video ${cameraActive ? '' : 'camera-viewport--active'}`}
                                style={{ transform: 'scaleX(-1)', display: cameraActive ? 'block' : 'none' }} />
                            <canvas ref={canvasRef} style={{ display: 'none' }} />

                            {!cameraActive && (
                                <div className="camera-viewport__placeholder">
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1" strokeLinecap="round" strokeLinejoin="round">
                                        <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z"/>
                                        <circle cx="12" cy="13" r="4"/>
                                    </svg>
                                    <span>Click "Start Camera" to begin</span>
                                </div>
                            )}

                            {/* Letter badge */}
                            {cameraActive && (
                                <div style={{
                                    position:'absolute', top:10, right:10,
                                    background:'rgba(0,0,0,0.75)', borderRadius:10,
                                    padding:'6px 14px', textAlign:'center', minWidth:64,
                                    border:`2px solid ${cooldown?'#2ecc71':pending?'#00bfff':'transparent'}`,
                                }}>
                                    <div style={{fontSize:'2.8rem',fontWeight:800,color:'#fff',lineHeight:1,fontFamily:'monospace'}}>
                                        {label||'—'}
                                    </div>
                                    <div style={{fontSize:'0.7rem',color:'#aaa',marginTop:2}}>
                                        {Math.round(confidence*100)}%
                                    </div>
                                </div>
                            )}

                            {/* Progress bar */}
                            {cameraActive && pending && !cooldown && (
                                <div style={{
                                    position:'absolute',bottom:0,left:0,right:0,height:26,
                                    background:'rgba(0,0,0,0.6)',overflow:'hidden',
                                    borderBottomLeftRadius:8,borderBottomRightRadius:8,
                                }}>
                                    <div style={{
                                        height:'100%',width:`${pendingPct*100}%`,
                                        background:'linear-gradient(90deg,#00bfff,#0060ff)',
                                        transition:'width 0.1s linear',
                                    }}/>
                                    <div style={{
                                        position:'absolute',inset:0,display:'flex',
                                        alignItems:'center',justifyContent:'center',
                                        fontSize:'0.75rem',color:'#fff',fontWeight:600,
                                    }}>
                                        Hold: {pending}
                                    </div>
                                </div>
                            )}
                        </div>

                        {/* Word row */}
                        {cameraActive && (
                            <div style={{marginTop:10,display:'flex',alignItems:'center',gap:8,flexWrap:'wrap'}}>
                                <span style={{fontSize:'0.78rem',color:'#888',textTransform:'uppercase',letterSpacing:'0.05em'}}>Word:</span>
                                <span style={{fontFamily:'monospace',fontSize:'1.4rem',fontWeight:700,color:'#00bfff',minWidth:40}}>
                                    {word||'…'}
                                </span>
                                <div style={{marginLeft:'auto',display:'flex',gap:6}}>
                                    <button className="btn btn--primary" style={{padding:'4px 12px',fontSize:'0.78rem'}} onClick={()=>handleControl('commit')} disabled={!word}>✓ Commit</button>
                                    <button className="btn btn--ghost"   style={{padding:'4px 12px',fontSize:'0.78rem'}} onClick={()=>handleControl('backspace')}>⌫</button>
                                    <button className="btn btn--danger"  style={{padding:'4px 12px',fontSize:'0.78rem'}} onClick={()=>handleControl('clear')}>✕ Clear</button>
                                </div>
                            </div>
                        )}

                        {/* Suggestions */}
                        {suggestions.length > 0 && (
                            <div style={{marginTop:8,display:'flex',gap:6,flexWrap:'wrap'}}>
                                {suggestions.map((s,i) => (
                                    <button key={s} className="btn btn--secondary" style={{padding:'3px 12px',fontSize:'0.78rem'}} onClick={()=>pickSuggestion(s)}>
                                        {i+1}. {s}
                                    </button>
                                ))}
                            </div>
                        )}
                    </div>
                </div>

                {/* ═══ OUTPUT PANEL ═══ */}
                <div className="translate-panel translate-panel--text-output">
                    <div className="translate-panel__header">
                        <label className="translate-panel__label">Translated Text</label>
                        <div className="translate-panel__controls">
                            {fullText && (
                                <>
                                    <button className="btn btn--ghost" onClick={copyTranslation} title="Copy">
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="16" height="16">
                                            <rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>
                                        </svg>
                                    </button>
                                    <button className="btn btn--ghost" onClick={()=>handleControl('clear')} title="Clear">
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="16" height="16">
                                            <line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>
                                        </svg>
                                    </button>
                                </>
                            )}
                        </div>
                    </div>

                    <div className="translate-panel__body">
                        {fullText ? (
                            <div className="text-output">
                                <p className="text-output__text" style={{fontFamily:'monospace',letterSpacing:'0.04em'}}>{fullText}</p>
                            </div>
                        ) : (
                            <div className="translate-panel__placeholder">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" strokeLinejoin="round">
                                    <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>
                                </svg>
                                <span>Translated text will appear here</span>
                            </div>
                        )}

                        {sentence.length > 0 && (
                            <div className="detected-signs" style={{marginTop:16}}>
                                <h4 className="detected-signs__title">Words</h4>
                                <div className="detected-signs__list">
                                    {sentence.map((w,i) => (
                                        <div className="detected-sign" key={i}>
                                            <span className="detected-sign__label">{w}</span>
                                        </div>
                                    ))}
                                </div>
                            </div>
                        )}

                        <div style={{marginTop:20,padding:'12px 16px',background:'rgba(0,191,255,0.06)',borderRadius:8,border:'1px solid rgba(0,191,255,0.15)'}}>
                            <p style={{fontSize:'0.8rem',color:'#888',margin:0,lineHeight:1.7}}>
                                <strong style={{color:'#aaa'}}>How to use:</strong><br/>
                                Hold each ASL letter steady for ~0.5 s to confirm it.<br/>
                                ✓ Commit finishes a word · ⌫ deletes a letter · ✕ clears all.<br/>
                                Tap a suggestion (1–3) to auto-complete the word.
                            </p>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    )
}
