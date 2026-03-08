export default function HomePage() {
    return (
        <>
            {/* ═══ HERO SECTION ═══ */}
            <section className="hero" id="hero-section">
                <h1 className="hero__title" id="hero-title">
                    Bridging Worlds, One Sign at a Time
                </h1>
                <p className="hero__description" id="hero-description">
                    <strong>Palm Pulse</strong> is revolutionizing how we connect with the deaf and hard-of-hearing community. Our cutting-edge AI translates sign language in real-time, breaking down communication barriers that have existed for generations.
                </p>
            </section>

            {/* ═══ FEATURES ═══ */}
            <section className="features" id="features-section">
                <div className="feature-card" id="feature-for-everyone">
                    <div className="feature-card__icon">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
                            <path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2" />
                            <circle cx="9" cy="7" r="4" />
                            <path d="M22 21v-2a4 4 0 0 0-3-3.87" />
                            <path d="M16 3.13a4 4 0 0 1 0 7.75" />
                        </svg>
                    </div>
                    <h3 className="feature-card__title">For Everyone</h3>
                    <p className="feature-card__description">
                        Whether you're learning ASL for the first time or need instant translation, Palm Pulse makes sign language accessible to all.
                    </p>
                </div>

                <div className="feature-card" id="feature-realtime">
                    <div className="feature-card__icon">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
                            <circle cx="12" cy="12" r="10" />
                            <path d="M12 8v4l2 2" />
                        </svg>
                    </div>
                    <h3 className="feature-card__title">Real-Time Translation</h3>
                    <p className="feature-card__description">
                        Our advanced computer vision technology recognizes signs instantly, enabling fluid, natural conversations.
                    </p>
                </div>

                <div className="feature-card" id="feature-empowering">
                    <div className="feature-card__icon">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeLinecap="round" strokeLinejoin="round">
                            <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" />
                        </svg>
                    </div>
                    <h3 className="feature-card__title">Empowering Voices</h3>
                    <p className="feature-card__description">
                        We believe every person deserves to be heard. Palm Pulse gives the deaf community the tools to communicate freely and confidently.
                    </p>
                </div>
            </section>

            {/* ═══ BOTTOM ICON ═══ */}
            <div className="bottom-icon" id="bottom-icon-section">
                <div className="bottom-icon__wrapper" id="bottom-translate-icon" title="Translate">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
                        <rect x="3" y="3" width="18" height="18" rx="3" />
                        <line x1="8" y1="9" x2="16" y2="9" />
                        <line x1="8" y1="13" x2="14" y2="13" />
                        <line x1="8" y1="17" x2="11" y2="17" />
                    </svg>
                </div>
            </div>
        </>
    )
}
