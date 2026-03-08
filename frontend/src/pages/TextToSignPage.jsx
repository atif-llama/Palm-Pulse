import { useState, useCallback, useRef } from 'react'

const SPOKEN_LANGUAGES = [
    { code: 'en', name: 'English' },
    { code: 'es', name: 'Spanish' },
    { code: 'fr', name: 'French' },
    { code: 'de', name: 'German' },
    { code: 'it', name: 'Italian' },
    { code: 'pt', name: 'Portuguese' },
    { code: 'ru', name: 'Russian' },
    { code: 'zh', name: 'Chinese' },
    { code: 'ja', name: 'Japanese' },
    { code: 'ko', name: 'Korean' },
    { code: 'ar', name: 'Arabic' },
    { code: 'hi', name: 'Hindi' },
    { code: 'nl', name: 'Dutch' },
    { code: 'sv', name: 'Swedish' },
    { code: 'pl', name: 'Polish' },
    { code: 'tr', name: 'Turkish' },
]

const SIGNED_LANGUAGES = [
    { code: 'ase', name: 'American Sign Language (ASL)' },
    { code: 'bfi', name: 'British Sign Language (BSL)' },
    { code: 'gsg', name: 'German Sign Language (DGS)' },
    { code: 'fsl', name: 'French Sign Language (LSF)' },
    { code: 'ils', name: 'International Sign' },
    { code: 'sgg', name: 'Swiss-German Sign Language' },
    { code: 'jsl', name: 'Japanese Sign Language' },
    { code: 'csl', name: 'Chinese Sign Language' },
    { code: 'bzs', name: 'Brazilian Sign Language (Libras)' },
    { code: 'isr', name: 'Israeli Sign Language' },
    { code: 'rsl', name: 'Russian Sign Language' },
]

const API_BASE = 'https://us-central1-sign-mt.cloudfunctions.net/spoken_text_to_signed_pose'

export default function TextToSignPage() {
    const [text, setText] = useState('')
    const [spokenLang, setSpokenLang] = useState('en')
    const [signedLang, setSignedLang] = useState('ase')
    const [poseUrl, setPoseUrl] = useState(null)
    const [loading, setLoading] = useState(false)
    const [error, setError] = useState(null)
    const debounceRef = useRef(null)

    const translate = useCallback((inputText, spoken, signed) => {
        if (!inputText.trim()) {
            setPoseUrl(null)
            setError(null)
            return
        }

        setLoading(true)
        setError(null)

        const url = `${API_BASE}?text=${encodeURIComponent(inputText.trim())}&spoken=${spoken}&signed=${signed}`
        setPoseUrl(url)
        setLoading(false)
    }, [])

    const handleTextChange = (e) => {
        const val = e.target.value
        setText(val)

        if (debounceRef.current) clearTimeout(debounceRef.current)
        debounceRef.current = setTimeout(() => {
            translate(val, spokenLang, signedLang)
        }, 500)
    }

    const handleSpokenLangChange = (e) => {
        setSpokenLang(e.target.value)
        if (text.trim()) translate(text, e.target.value, signedLang)
    }

    const handleSignedLangChange = (e) => {
        setSignedLang(e.target.value)
        if (text.trim()) translate(text, spokenLang, e.target.value)
    }

    const handleClear = () => {
        setText('')
        setPoseUrl(null)
        setError(null)
    }

    return (
        <div className="translate-page" id="text-to-sign-page">
            <div className="translate-page__header">
                <div className="translate-page__icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                        <path d="M5 8l6 6" />
                        <path d="M4 14l6-6 2-3" />
                        <path d="M2 5h12" />
                        <path d="M7 2h1" />
                        <path d="M22 22l-5-10-5 10" />
                        <path d="M14 18h6" />
                    </svg>
                </div>
                <h1 className="translate-page__title">Text to Sign</h1>
                <p className="translate-page__subtitle">
                    Type text in any language and see it translated to sign language in real-time
                </p>
            </div>

            <div className="translate-container" id="translate-container">
                {/* ═══ INPUT PANEL ═══ */}
                <div className="translate-panel translate-panel--input" id="input-panel">
                    <div className="translate-panel__header">
                        <label className="translate-panel__label" htmlFor="spoken-lang-select">Spoken Language</label>
                        <select
                            id="spoken-lang-select"
                            className="translate-panel__select"
                            value={spokenLang}
                            onChange={handleSpokenLangChange}
                        >
                            {SPOKEN_LANGUAGES.map(l => (
                                <option key={l.code} value={l.code}>{l.name}</option>
                            ))}
                        </select>
                    </div>

                    <div className="translate-panel__body">
                        <textarea
                            id="text-input"
                            className="translate-panel__textarea"
                            value={text}
                            onChange={handleTextChange}
                            placeholder="Type something to translate..."
                            maxLength={500}
                            rows={6}
                        />
                        <div className="translate-panel__footer">
                            <span className="translate-panel__charcount">{text.length}/500</span>
                            {text && (
                                <button className="translate-panel__clear" onClick={handleClear} id="clear-btn">
                                    Clear
                                </button>
                            )}
                        </div>
                    </div>
                </div>

                {/* ═══ SWAP BUTTON ═══ */}
                <div className="translate-swap" id="swap-direction">
                    <div className="translate-swap__icon">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
                            <path d="M5 12h14" />
                            <path d="M12 5l7 7-7 7" />
                        </svg>
                    </div>
                </div>

                {/* ═══ OUTPUT PANEL ═══ */}
                <div className="translate-panel translate-panel--output" id="output-panel">
                    <div className="translate-panel__header">
                        <label className="translate-panel__label" htmlFor="signed-lang-select">Sign Language</label>
                        <select
                            id="signed-lang-select"
                            className="translate-panel__select"
                            value={signedLang}
                            onChange={handleSignedLangChange}
                        >
                            {SIGNED_LANGUAGES.map(l => (
                                <option key={l.code} value={l.code}>{l.name}</option>
                            ))}
                        </select>
                    </div>

                    <div className="translate-panel__body translate-panel__body--output">
                        {loading && (
                            <div className="translate-panel__loading" id="loading-indicator">
                                <div className="spinner"></div>
                                <span>Translating...</span>
                            </div>
                        )}

                        {error && (
                            <div className="translate-panel__error" id="error-message">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" width="20" height="20">
                                    <circle cx="12" cy="12" r="10" />
                                    <line x1="15" y1="9" x2="9" y2="15" />
                                    <line x1="9" y1="9" x2="15" y2="15" />
                                </svg>
                                {error}
                            </div>
                        )}

                        {!loading && !error && poseUrl && (
                            <div className="translate-panel__pose" id="pose-viewer">
                                <pose-viewer
                                    src={poseUrl}
                                    width="320"
                                    loop={true}
                                    autoplay={true}
                                    style={{ width: '100%', maxHeight: '300px' }}
                                />
                                {/* Fallback: direct link */}
                                <a
                                    href={poseUrl}
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    className="translate-panel__download"
                                    id="download-pose"
                                >
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" width="16" height="16">
                                        <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                                        <polyline points="7,10 12,15 17,10" />
                                        <line x1="12" y1="15" x2="12" y2="3" />
                                    </svg>
                                    Download Pose File
                                </a>
                            </div>
                        )}

                        {!loading && !error && !poseUrl && (
                            <div className="translate-panel__placeholder" id="output-placeholder">
                                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" strokeLinejoin="round">
                                    <path d="M18 11V6a2 2 0 0 0-4 0v1" />
                                    <path d="M14 10V4a2 2 0 0 0-4 0v2" />
                                    <path d="M10 10.5V6a2 2 0 0 0-4 0v8" />
                                    <path d="M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.9-5.7-2.4" />
                                    <path d="M6 14l-1.5-1.5a2 2 0 0 0-3 2.5L6 21" />
                                </svg>
                                <span>Translation will appear here</span>
                            </div>
                        )}
                    </div>
                </div>
            </div>
        </div>
    )
}
