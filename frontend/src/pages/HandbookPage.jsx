import { useState } from 'react'

const ASL_ALPHABET = [
    { letter: 'A', description: 'Make a fist with your thumb resting on the side of your index finger.' },
    { letter: 'B', description: 'Hold your hand up flat with fingers together and thumb tucked across your palm.' },
    { letter: 'C', description: 'Curve your fingers and thumb into a C shape, like holding a cup.' },
    { letter: 'D', description: 'Touch your thumb to your middle, ring, and pinky fingers while your index finger points up.' },
    { letter: 'E', description: 'Curl all your fingers down with your thumb tucked under your fingertips.' },
    { letter: 'F', description: 'Touch your index finger and thumb together in a circle, keeping other fingers straight.' },
    { letter: 'G', description: 'Point your index finger and thumb sideways, parallel to the ground.' },
    { letter: 'H', description: 'Extend your index and middle fingers together, pointing sideways.' },
    { letter: 'I', description: 'Make a fist and extend only your pinky finger straight up.' },
    { letter: 'J', description: 'Start with an "I" handshape and trace a J in the air with your pinky.' },
    { letter: 'K', description: 'Point your index and middle fingers up in a V, with your thumb between them.' },
    { letter: 'L', description: 'Extend your index finger up and thumb out to form an L shape.' },
    { letter: 'M', description: 'Place your thumb under your first three fingers, which drape over.' },
    { letter: 'N', description: 'Place your thumb under your first two fingers, which drape over.' },
    { letter: 'O', description: 'Curve all your fingers and thumb together to form an O shape.' },
    { letter: 'P', description: 'Like K but pointed downward — index and middle fingers extended, thumb between.' },
    { letter: 'Q', description: 'Like G but pointed downward — index finger and thumb pinched together, pointing down.' },
    { letter: 'R', description: 'Cross your index and middle fingers while making a fist.' },
    { letter: 'S', description: 'Make a fist with your thumb across the front of your fingers.' },
    { letter: 'T', description: 'Place your thumb between your index and middle fingers while making a fist.' },
    { letter: 'U', description: 'Extend your index and middle fingers together pointing up, thumb tucked.' },
    { letter: 'V', description: 'Extend your index and middle fingers apart in a V shape.' },
    { letter: 'W', description: 'Extend your index, middle, and ring fingers apart, thumb holds pinky.' },
    { letter: 'X', description: 'Make a fist and hook your index finger like a claw.' },
    { letter: 'Y', description: 'Extend your thumb and pinky out while folding the other three fingers down.' },
    { letter: 'Z', description: 'Point your index finger and trace a Z in the air.' },
]

const COMMON_PHRASES = [
    { phrase: 'Hello', description: 'Open hand wave near your forehead, moving outward.' },
    { phrase: 'Thank You', description: 'Touch your chin with your fingertips and move your hand forward and down.' },
    { phrase: 'Please', description: 'Rub your flat hand in a circle on your chest.' },
    { phrase: 'Sorry', description: 'Make a fist and rub it in a circle on your chest.' },
    { phrase: 'Yes', description: 'Make a fist and nod it up and down, like a nodding head.' },
    { phrase: 'No', description: 'Snap your index and middle fingers together with your thumb.' },
    { phrase: 'I Love You', description: 'Extend your thumb, index finger, and pinky while folding the other two fingers.' },
    { phrase: 'Help', description: 'Place your flat hand on your fist and lift both hands up together.' },
    { phrase: 'Friend', description: 'Hook index fingers together, then flip and hook again.' },
    { phrase: 'Good Morning', description: 'Sign "good" then "morning" — flat hand from chin outward, then arm rising like the sun.' },
]

export default function HandbookPage() {
    const [activeTab, setActiveTab] = useState('alphabet')
    const [searchTerm, setSearchTerm] = useState('')

    const filteredAlphabet = ASL_ALPHABET.filter(
        (item) =>
            item.letter.toLowerCase().includes(searchTerm.toLowerCase()) ||
            item.description.toLowerCase().includes(searchTerm.toLowerCase())
    )

    const filteredPhrases = COMMON_PHRASES.filter(
        (item) =>
            item.phrase.toLowerCase().includes(searchTerm.toLowerCase()) ||
            item.description.toLowerCase().includes(searchTerm.toLowerCase())
    )

    return (
        <div className="handbook-page" id="handbook-page">
            <div className="translate-page__header">
                <div className="translate-page__icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
                        <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
                        <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
                        <line x1="12" y1="6" x2="12" y2="14" />
                        <line x1="8" y1="10" x2="16" y2="10" />
                    </svg>
                </div>
                <h1 className="translate-page__title">ASL Handbook</h1>
                <p className="translate-page__subtitle">
                    Learn the basics of American Sign Language with our quick reference guide
                </p>
            </div>

            {/* ═══ SEARCH & TABS ═══ */}
            <div className="handbook-controls" id="handbook-controls">
                <div className="handbook-search">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" width="18" height="18">
                        <circle cx="11" cy="11" r="8" />
                        <line x1="21" y1="21" x2="16.65" y2="16.65" />
                    </svg>
                    <input
                        type="text"
                        className="handbook-search__input"
                        placeholder="Search signs..."
                        value={searchTerm}
                        onChange={(e) => setSearchTerm(e.target.value)}
                        id="handbook-search"
                    />
                </div>

                <div className="handbook-tabs" id="handbook-tabs">
                    <button
                        className={`handbook-tab ${activeTab === 'alphabet' ? 'handbook-tab--active' : ''}`}
                        onClick={() => setActiveTab('alphabet')}
                        id="tab-alphabet"
                    >
                        ASL Alphabet
                    </button>
                    <button
                        className={`handbook-tab ${activeTab === 'phrases' ? 'handbook-tab--active' : ''}`}
                        onClick={() => setActiveTab('phrases')}
                        id="tab-phrases"
                    >
                        Common Phrases
                    </button>
                </div>
            </div>

            {/* ═══ CONTENT ═══ */}
            <div className="handbook-content" id="handbook-content">
                {activeTab === 'alphabet' && (
                    <div className="handbook-grid" id="alphabet-grid">
                        {filteredAlphabet.map((item) => (
                            <div className="handbook-card" key={item.letter}>
                                <div className="handbook-card__letter">{item.letter}</div>
                                <p className="handbook-card__description">{item.description}</p>
                            </div>
                        ))}
                        {filteredAlphabet.length === 0 && (
                            <div className="handbook-empty">No letters match your search.</div>
                        )}
                    </div>
                )}

                {activeTab === 'phrases' && (
                    <div className="handbook-grid handbook-grid--phrases" id="phrases-grid">
                        {filteredPhrases.map((item) => (
                            <div className="handbook-card handbook-card--phrase" key={item.phrase}>
                                <div className="handbook-card__phrase">{item.phrase}</div>
                                <p className="handbook-card__description">{item.description}</p>
                            </div>
                        ))}
                        {filteredPhrases.length === 0 && (
                            <div className="handbook-empty">No phrases match your search.</div>
                        )}
                    </div>
                )}
            </div>
        </div>
    )
}
