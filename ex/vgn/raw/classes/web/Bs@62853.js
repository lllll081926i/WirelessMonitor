class Bs {
  sampleRate = 192e3;
  addBand(e, t, A, i = "P") {
    let a = 0;
    switch (i) {
      case "P":
      case "HP":
        a = this.designPeakingEq(e, t, A);
        break;
      case "LS":
        a = this.designLowShelfEq(e, t, A);
        break;
      case "HS":
        a = this.designHighShelfEq(e, t, A);
        break;
      case "LP":
        a = this.designLowPassEq(e, t, A);
        break;
      default:
        a = 0;
    }
    return a;
  }
  designPeakingEq(e, t, A) {
    const i = (2 * Math.PI * e) / this.sampleRate,
      a = Math.pow(10, t / 40),
      s = Math.sin(i) / (2 * A),
      n = 1 + s / a;
    return [
      (1 + s * a) / n,
      (-2 * Math.cos(i)) / n,
      (1 - s * a) / n,
      (-2 * Math.cos(i)) / n,
      (1 - s / a) / n,
    ];
  }
  designLowShelfEq(e, t, A) {
    const i = (2 * Math.PI * e) / this.sampleRate,
      a = Math.pow(10, t / 40),
      s = Math.sin(i) / (2 * A),
      n = 2 * Math.sqrt(a) * s,
      o = a * (a + 1 - (a - 1) * Math.cos(i) + n),
      r = 2 * a * (a - 1 - (a + 1) * Math.cos(i)),
      l = a * (a + 1 - (a - 1) * Math.cos(i) - n),
      c = a + 1 + (a - 1) * Math.cos(i) + n;
    return [
      o / c,
      r / c,
      l / c,
      (-2 * (a - 1 + (a + 1) * Math.cos(i))) / c,
      (a + 1 + (a - 1) * Math.cos(i) - n) / c,
    ];
  }
  designHighShelfEq(e, t, A) {
    const i = (2 * Math.PI * e) / this.sampleRate,
      a = Math.pow(10, t / 40),
      s = Math.sin(i) / (2 * A),
      n = 2 * Math.sqrt(a) * s,
      o = a * (a + 1 + (a - 1) * Math.cos(i) + n),
      r = -2 * a * (a - 1 + (a + 1) * Math.cos(i)),
      l = a * (a + 1 + (a - 1) * Math.cos(i) - n),
      c = a + 1 - (a - 1) * Math.cos(i) + n;
    return [
      o / c,
      r / c,
      l / c,
      (2 * (a - 1 - (a + 1) * Math.cos(i))) / c,
      (a + 1 - (a - 1) * Math.cos(i) - n) / c,
    ];
  }
  designLowPassEq(e, t, A) {
    const i = (2 * Math.PI * e) / this.sampleRate,
      a = Math.sin(i) / (2 * A),
      s = Math.cos(i),
      n = Math.pow(10, t / 20),
      o = 1 + a;
    return [
      (n * (1 - s)) / 2 / o,
      (n * (1 - s)) / o,
      (n * (1 - s)) / 2 / o,
      (-2 * s) / o,
      (1 - a) / o,
    ];
  }
  designHighPassEq(e, t, A) {
    const i = (2 * Math.PI * e) / this.sampleRate,
      a = Math.sin(i) / (2 * A),
      s = Math.cos(i),
      n = Math.pow(10, t / 20),
      o = 1 + a;
    return [
      (n * (1 + s)) / 2 / o,
      (-n * (1 + s)) / o,
      (n * (1 + s)) / 2 / o,
      (-2 * s) / o,
      (1 - a) / o,
    ];
  }
  calculateSosResponse(e, t) {
    const [A, i, a, s, n] = e,
      o = A + i * Math.cos(-t) + a * Math.cos(-2 * t),
      r = i * Math.sin(-t) + a * Math.sin(-2 * t),
      l = Math.sqrt(o * o + r * r),
      c = 1 + s * Math.cos(-t) + n * Math.cos(-2 * t),
      d = s * Math.sin(-t) + n * Math.sin(-2 * t);
    return l / Math.sqrt(c * c + d * d);
  }
  getFrequencyResponse(e, t = 15, A = this.sampleRate, i = 200) {
    const a = [],
      s = Math.log10(t),
      n = (Math.log10(A) - s) / (i - 1);
    for (let o = 0; o < i; o++) {
      const t = Math.pow(10, s + o * n),
        A = (2 * Math.PI * t) / this.sampleRate;
      let i = 1;
      for (const a of e) {
        i *= this.calculateSosResponse(a.coefficients, A);
      }
      const r = 20 * Math.log10(i);
      a.push({ frequency: t, magnitude: i, magnitudeDb: r });
    }
    return a;
  }
  getFrequencyResponseXYValues(e, t = 15, A = this.sampleRate, i = 200) {
    const a = this.getFrequencyResponse(e, t, A, i);
    return {
      xAxis: a.map((e) => e.frequency),
      yAxis: a.map((e) => e.magnitudeDb),
      dataPoints: a,
    };
  }
}