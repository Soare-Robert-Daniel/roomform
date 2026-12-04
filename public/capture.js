// The processor never writes input samples to its output.
class Capture extends AudioWorkletProcessor {
  constructor() {
    super();
    this.chunk = new Float32Array(2048);
    this.used = 0;
  }
  process(inputs) {
    const channel = inputs[0][0];
    if (channel) {
      for (const sample of channel) {
        this.chunk[this.used++] = sample;
        if (this.used === this.chunk.length) {
          this.port.postMessage({ samples: this.chunk, endTime: (currentFrame + channel.length) / sampleRate }, [this.chunk.buffer]);
          this.chunk = new Float32Array(2048);
          this.used = 0;
        }
      }
    }
    return true;
  }
}
registerProcessor("roomform-capture", Capture);
