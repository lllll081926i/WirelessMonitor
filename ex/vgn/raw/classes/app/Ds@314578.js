class Ds {
  events = new Map();
  inputReportEvents = new Map();
  subscribe(e, t) {
    if ("function" != typeof t) throw new Error("Handler must be a function");
    (this.events.has(e) || this.events.set(e, new Set()),
      this.events.get(e).add(t));
  }
  publish(e, t) {
    const r = this.events.get(e);
    r &&
      r.forEach((r) => {
        try {
          r(t);
        } catch (t) {
          console.error(`Error in event handler for ${e}:`, t);
        }
      });
  }
  unsubscribe(e, t) {
    const r = this.events.get(e);
    r && (r.delete(t), 0 === r.size && this.events.delete(e));
  }
  clear() {
    this.events.clear();
  }
  subscribeInputReportEvent(e, t) {
    if ("function" != typeof t) throw new Error("Handler must be a function");
    this.inputReportEvents.has(e) || this.inputReportEvents.set(e, t);
  }
  publishInputReportEvent(e, t) {
    const r = this.inputReportEvents.get(e);
    r && r(t);
  }
  unsubscribeInputReportEvent(e) {
    if (!this.inputReportEvents.has(e))
      throw new Error(`No subscription for event '${e}'.`);
    this.inputReportEvents.delete(e);
  }
}