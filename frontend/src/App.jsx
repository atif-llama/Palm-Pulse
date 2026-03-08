import { BrowserRouter, Routes, Route } from 'react-router-dom'
import Navbar from './components/Navbar'
import HomePage from './pages/HomePage'
import TextToSignPage from './pages/TextToSignPage'
import SignToTextPage from './pages/SignToTextPage'
import HandbookPage from './pages/HandbookPage'
import './App.css'

function App() {
  return (
    <BrowserRouter>
      <Navbar />
      <Routes>
        <Route path="/" element={<HomePage />} />
        <Route path="/text-to-sign" element={<TextToSignPage />} />
        <Route path="/sign-to-text" element={<SignToTextPage />} />
        <Route path="/handbook" element={<HandbookPage />} />
      </Routes>
    </BrowserRouter>
  )
}

export default App
