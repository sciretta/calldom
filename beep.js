const WS_URL = "ws://localhost:3000/ws";
// const WS_URL = "wss://calldom-production.up.railway.app/ws";

const ws = new WebSocket("ws://localhost:3000/ws");
const Speaker = require("speaker");

const speaker = new Speaker({
  channels: 1,

  bitDepth: 16,

  sampleRate: 44100,

  signed: true,
});

ws.onopen = () => {
  console.log("Connected");

  // wait 1 second so the iOS app is already connected
  setInterval(() => {
    const sampleRate = 44100;
    const frequency = 440;
    const duration = 0.5;

    const samples = Math.floor(sampleRate * duration);

    // THIS MATCHES YOUR APP
    const pcm = new Int16Array(samples);

    for (let i = 0; i < samples; i++) {
      const t = i / sampleRate;

      pcm[i] = Math.floor(Math.sin(2 * Math.PI * frequency * t) * 0.5 * 32767);
    }

    ws.send(Buffer.from(pcm.buffer));

    console.log("beep sent");
  }, 3000);
};

ws.onmessage = async (event) => {
  const blob = event.data;

  const arrayBuffer = await blob.arrayBuffer();

  speaker.write(Buffer.from(arrayBuffer));
};

ws.onclose = () => {
  console.log("closed");
};

ws.onerror = (err) => {
  console.error("WebSocket error:", err);
};
