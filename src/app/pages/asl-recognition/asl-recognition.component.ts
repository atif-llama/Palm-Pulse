import {
  Component,
  ElementRef,
  OnDestroy,
  OnInit,
  ViewChild,
  NgZone,
} from '@angular/core';
import {CommonModule} from '@angular/common';
import {IonButton, IonContent, IonHeader, IonIcon, IonTitle, IonToolbar} from '@ionic/angular/standalone';
import {addIcons} from 'ionicons';
import {trashOutline, checkmarkOutline, backspaceOutline, videocamOutline} from 'ionicons/icons';

const WS_URL = 'ws://localhost:8765/ws/asl';
const FRAME_INTERVAL_MS = 80; // ~12 fps to server

@Component({
  selector: 'app-asl-recognition',
  templateUrl: './asl-recognition.component.html',
  styleUrls: ['./asl-recognition.component.scss'],
  standalone: true,
  imports: [CommonModule, IonHeader, IonToolbar, IonTitle, IonContent, IonButton, IonIcon],
})
export class AslRecognitionComponent implements OnInit, OnDestroy {
  @ViewChild('video', {static: true}) videoRef!: ElementRef<HTMLVideoElement>;
  @ViewChild('canvas', {static: true}) canvasRef!: ElementRef<HTMLCanvasElement>;

  label = '';
  confidence = 0;
  pending = '';
  pendingPct = 0;
  word = '';
  sentence: string[] = [];
  suggestions: string[] = [];
  cooldown = false;
  connected = false;
  error = '';

  private ws: WebSocket | null = null;
  private stream: MediaStream | null = null;
  private frameTimer: any = null;

  constructor(private zone: NgZone) {
    addIcons({trashOutline, checkmarkOutline, backspaceOutline, videocamOutline});
  }

  get fullText(): string {
    return [...this.sentence, this.word].filter(Boolean).join(' ');
  }

  async ngOnInit() {
    await this.startCamera();
    this.connectWs();
  }

  ngOnDestroy() {
    this.stopAll();
  }

  private async startCamera() {
    try {
      this.stream = await navigator.mediaDevices.getUserMedia({video: {facingMode: 'user'}, audio: false});
      this.videoRef.nativeElement.srcObject = this.stream;
      await this.videoRef.nativeElement.play();
    } catch (e) {
      this.zone.run(() => (this.error = 'Camera access denied.'));
    }
  }

  private connectWs() {
    this.ws = new WebSocket(WS_URL);
    this.ws.onopen = () => {
      this.zone.run(() => {
        this.connected = true;
        this.error = '';
      });
      this.startSendingFrames();
    };
    this.ws.onmessage = e => {
      const d = JSON.parse(e.data);
      this.zone.run(() => {
        this.label      = d.label || '';
        this.confidence = d.confidence || 0;
        this.pending    = d.pending || '';
        this.pendingPct = d.pending_pct || 0;
        this.word       = d.word || '';
        this.sentence   = d.sentence || [];
        this.suggestions= d.suggestions || [];
        this.cooldown   = d.cooldown || false;
      });
    };
    this.ws.onclose = () => {
      this.zone.run(() => {
        this.connected = false;
        this.error = 'Disconnected from server. Is asl_server.py running?';
      });
      clearInterval(this.frameTimer);
    };
    this.ws.onerror = () => {
      this.zone.run(() => (this.error = 'Cannot connect to ASL server (ws://localhost:8765). Run: uvicorn asl_server:app --port 8765'));
    };
  }

  private startSendingFrames() {
    const video  = this.videoRef.nativeElement;
    const canvas = this.canvasRef.nativeElement;
    const ctx    = canvas.getContext('2d')!;

    this.frameTimer = setInterval(() => {
      if (!this.ws || this.ws.readyState !== WebSocket.OPEN) return;
      if (video.readyState < 2) return;

      canvas.width  = 320;
      canvas.height = 240;
      ctx.drawImage(video, 0, 0, 320, 240);
      const b64 = canvas.toDataURL('image/jpeg', 0.7).split(',')[1];
      this.ws.send(JSON.stringify({frame: b64}));
    }, FRAME_INTERVAL_MS);
  }

  private send(obj: object) {
    if (this.ws?.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify(obj));
    }
  }

  commitWord() {
    this.send({type: 'control', cmd: 'commit'});
  }

  backspace() {
    this.send({type: 'control', cmd: 'backspace'});
  }

  clearAll() {
    this.send({type: 'control', cmd: 'clear'});
  }

  pickSuggestion(w: string) {
    this.sentence.push(w.toUpperCase());
    this.word = '';
    this.send({type: 'control', cmd: 'clear'});
  }

  private stopAll() {
    clearInterval(this.frameTimer);
    this.ws?.close();
    this.stream?.getTracks().forEach(t => t.stop());
  }
}
