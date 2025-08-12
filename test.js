// Cliente A
const wsA = new WebSocket("ws://127.0.0.1:3000/ws");
wsA.binaryType = "arraybuffer";
wsA.onopen = () => {
  console.log("A conectado");
  wsA.send(Uint8Array.from([0x0a, 0x14, 0x1e]).buffer);
};
wsA.onmessage = (ev) => {
  const buf = new Uint8Array(ev.data);
  console.log(
    "A recibió binario (hex):",
    Array.from(buf)
      .map((b) => b.toString(16).padStart(2, "0"))
      .join(" ")
  );
};

// Cliente B
const wsB = new WebSocket("ws://127.0.0.1:3000/ws");
wsB.binaryType = "arraybuffer";
wsB.onopen = () => {
  console.log("B conectado");
  wsB.send(Uint8Array.from([0x01, 0x02, 0x03, 0x04, 0x05]).buffer);
};
wsB.onmessage = (ev) => {
  const buf = new Uint8Array(ev.data);
  console.log(
    "B recibió binario (hex):",
    Array.from(buf)
      .map((b) => b.toString(16).padStart(2, "0"))
      .join(" ")
  );
};
