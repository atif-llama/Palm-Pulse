import { useState, useRef, useEffect, useCallback } from 'react'

export default function SignToTextPage() {
    const videoRef = useRef(null)
    const canvasRef = useRef(null)
    const [stream, setStream] = useState(null)
    const [cameraActive, setCameraActive] = useState(false)
    const [translatedText, setTranslatedText] = useState('')
    const [detectedSigns, setDetectedSigns] = useState([])
    const [error, setError] = useState(null)

    const startCamera = useCallback(async () => {
        try {
            setError(null)
            const mediaStream = await navigator.mediaDevices.getUserMedia({
                video: { facingMode: 'user', width: 640, height: 480 },
                audio: false,
            })
            if (videoRef.current) {
                videoRef.current.srcObject = mediaStream
            }
            setStream(mediaStream)
            setCameraActive(true)
        } catch (err) {
            setError('Camera access denied. Please allow camera permissions to use Sign to Text.')
            console.error('Camera error:', err)
        }
    }, [])

    const stopCamera = useCallback(() => {
        if (stream) {
            stream.getTracks().forEach((track) => track.stop())
            setStream(null)
        }
        if (videoRef.current) {
            videoRef.current.srcObject = null
        }
        setCameraActive(false)
    }, [stream])

    // Cleanup on unmount
    useEffect(() => {
        return () => {
            if (stream) {
                stream.getTracks().forEach((track) => track.stop())
            }
        }
    }, [stream])

    // Demo: simulate detected signs for showcase
    const handleDemoDetection = () => {
        const demoSigns = [
            { sign: 'Hello', confidence: 0.95, time: new Date().toLocaleTimeString() },
            { sign: 'How', confidence: 0.88, time: new Date().toLocaleTimeString() },
            { sign: 'Are', confidence: 0.82, time: new Date().toLocaleTimeString() },
            { sign: 'You', confidence: 0.91, time: new Date().toLocaleTimeString() },
        ]
        setDetectedSigns(demoSigns)
        setTranslatedText('Hello, how are you?')
    }

    const clearTranslation = () => {
        setDetectedSigns([])
        setTranslatedText('')
    }

    const copyTranslation = async () => {
        if (translatedText) {
            try {
                await navigator.clipboard.writeText(translatedText)
            } catch (e) {
                console.error('Failed to copy:', e)
            }
        }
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
                <p className="translate-page__subtitle">
                    Use your webcam to capture sign language and translate it to text in real-time
                </p>
            </div>

            <div className="translate-container translate-container--sign" id="sign-translate-container">
                {/* ═══ WEBCAM PANEL ═══ */}
                <div className="translate-panel translate-panel--camera" id="camera-panel">
                    <div className="translate-panel__header">
                        <label className="translate-panel__label">Camera Feed</label>
                        <div className="translate-panel__controls">
                            {!cameraActive ? (
                                <button className="btn btn--primary" onClick={startCamera} id="start-camera-btn">
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" width="16" height="16">
                                        <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
                                        <circle cx="12" cy="13" r="4" />
                                    </svg>
                                    Start Camera
                                </button>
                            ) : (
                                <button className="btn btn--danger" onClick={stopCamera} id="stop-camera-btn">
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" width="16" height="16">
                                        <rect x="3" y="3" width="18" height="18" rx="2" ry="2" />
                                    </svg>
                                    Stop Camera
                                </button>
                            )}
                        </div>
                    </div>

                    <div className="translate-panel__body translate-panel__body--camera">
                        {error && (
                            <div className="translate-panel__error" id="camera-error">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="20" height="20">
                                    <circle cx="12" cy="12" r="10" />
                                    <line x1="15" y1="9" x2="9" y2="15" />
                                    <line x1="9" y1="9" x2="15" y2="15" />
                                </svg>
                                {error}
                            </div>
                        )}

                        <div className={`camera-viewport ${cameraActive ? 'camera-viewport--active' : ''}`} id="camera-viewport">
                            <video
                                ref={videoRef}
                                autoPlay
                                playsInline
                                muted
                                className="camera-viewport__video"
                            />
                            <canvas ref={canvasRef} className="camera-viewport__canvas" />

                            {!cameraActive && !error && (
                                <div className="camera-viewport__placeholder">
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1" strokeLinecap="round" strokeLinejoin="round">
                                        <path d="M23 19a2 2 0 0 1-2 2H3a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4l2-3h6l2 3h4a2 2 0 0 1 2 2z" />
                                        <circle cx="12" cy="13" r="4" />
                                    </svg>
                                    <span>Click "Start Camera" to begin</span>
                                </div>
                            )}

                            {cameraActive && (
                                <div className="camera-viewport__overlay">
                                    <div className="camera-viewport__dot"></div>
                                    <span>Recording</span>
                                </div>
                            )}
                        </div>

                        {cameraActive && (
                            <button className="btn btn--secondary btn--full" onClick={handleDemoDetection} id="demo-detect-btn">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="16" height="16">
                                    <polygon points="5,3 19,12 5,21" />
                                </svg>
                                Detect Signs (Demo)
                            </button>
                        )}
                    </div>
                </div>

                {/* ═══ OUTPUT PANEL ═══ */}
                <div className="translate-panel translate-panel--text-output" id="text-output-panel">
                    <div className="translate-panel__header">
                        <label className="translate-panel__label">Translated Text</label>
                        <div className="translate-panel__controls">
                            {translatedText && (
                                <>
                                    <button className="btn btn--ghost" onClick={copyTranslation} id="copy-btn" title="Copy">
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="16" height="16">
                                            <rect x="9" y="9" width="13" height="13" rx="2" ry="2" />
                                            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
                                        </svg>
                                    </button>
                                    <button className="btn btn--ghost" onClick={clearTranslation} id="clear-output-btn" title="Clear">
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="16" height="16">
                                            <line x1="18" y1="6" x2="6" y2="18" />
                                            <line x1="6" y1="6" x2="18" y2="18" />
                                        </svg>
                                    </button>
                                </>
                            )}
                        </div>
                    </div>

                    <div className="translate-panel__body">
                        {translatedText ? (
                            <div className="text-output" id="translated-text">
                                <p className="text-output__text">{translatedText}</p>
                            </div>
                        ) : (
                            <div className="translate-panel__placeholder" id="text-placeholder">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" strokeLinejoin="round">
                                    <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
                                </svg>
                                <span>Translated text will appear here</span>
                            </div>
                        )}

                        {/* Detected signs timeline */}
                        {detectedSigns.length > 0 && (
                            <div className="detected-signs" id="detected-signs">
                                <h4 className="detected-signs__title">Detected Signs</h4>
                                <div className="detected-signs__list">
                                    {detectedSigns.map((s, i) => (
                                        <div className="detected-sign" key={i}>
                                            <span className="detected-sign__label">{s.sign}</span>
                                            <span className="detected-sign__confidence">{Math.round(s.confidence * 100)}%</span>
                                        </div>
                                    ))}
                                </div>
                            </div>
                        )}
                    </div>
                </div>
            </div>
        </div>
    )
}
