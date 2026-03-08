import { Link, useLocation } from 'react-router-dom'

export default function Navbar() {
    const location = useLocation()

    const isActive = (path) => location.pathname === path

    return (
        <nav className="navbar" id="navbar">
            <Link to="/" className="navbar__logo" id="logo">
                <svg className="navbar__logo-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                    <path d="M18 11V6a2 2 0 0 0-4 0v1" />
                    <path d="M14 10V4a2 2 0 0 0-4 0v2" />
                    <path d="M10 10.5V6a2 2 0 0 0-4 0v8" />
                    <path d="M18 8a2 2 0 1 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.9-5.7-2.4" />
                    <path d="M6 14l-1.5-1.5a2 2 0 0 0-3 2.5L6 21" />
                </svg>
                Palm Pulse
            </Link>

            <ul className="navbar__links" id="nav-links">
                <li>
                    <Link to="/text-to-sign" className={`navbar__link ${isActive('/text-to-sign') ? 'navbar__link--active' : ''}`} id="nav-text-to-sign">
                        Text to Sign
                    </Link>
                </li>
                <li>
                    <Link to="/sign-to-text" className={`navbar__link ${isActive('/sign-to-text') ? 'navbar__link--active' : ''}`} id="nav-sign-to-text">
                        Sign to Text
                    </Link>
                </li>
                <li>
                    <Link to="/handbook" className={`navbar__link ${isActive('/handbook') ? 'navbar__link--active' : ''}`} id="nav-handbook">
                        Handbook
                    </Link>
                </li>
            </ul>

            <button className="navbar__settings" id="settings-btn" aria-label="Settings">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
                    <circle cx="12" cy="12" r="3" />
                    <path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42" />
                </svg>
            </button>
        </nav>
    )
}
