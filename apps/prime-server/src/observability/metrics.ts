/**
 * Minimal Prometheus metrics registry for prime-server.
 *
 * Node.js is single-threaded on the event loop, so simple mutable counters
 * are safe for synchronous request-handler increments. All gauges/counters
 * are process-global and exposed at /metrics in Prometheus text exposition.
 */

export type MetricLabels = Record<string, string>;

/** Default latency buckets (seconds): 5ms, 10ms, 25ms, 50ms, 100ms, 250ms, 500ms, 1s, 2.5s. */
export const LATENCY_BOUNDS = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1, 2.5];

interface CounterEntry {
  labels: MetricLabels;
  value: number;
}

interface GaugeEntry {
  labels: MetricLabels;
  value: number;
}

interface HistogramEntry {
  labels: MetricLabels;
  buckets: number[]; // cumulative counts per le boundary (+Inf last)
  sum: number;
  count: number;
}

class Registry {
  private counters = new Map<string, CounterEntry[]>();
  private gauges = new Map<string, GaugeEntry[]>();
  private histograms = new Map<string, { bounds: number[]; entries: HistogramEntry[] }>();

  counter(name: string, help: string, labelNames: string[] = []): Counter {
    if (!this.counters.has(name)) {
      this.counters.set(name, []);
    }
    return new Counter(this, name, help, labelNames);
  }

  gauge(name: string, help: string, labelNames: string[] = []): Gauge {
    if (!this.gauges.has(name)) {
      this.gauges.set(name, []);
    }
    return new Gauge(this, name, help, labelNames);
  }

  histogram(name: string, help: string, bounds: number[], labelNames: string[] = []): Histogram {
    if (!this.histograms.has(name)) {
      this.histograms.set(name, { bounds, entries: [] });
    }
    return new Histogram(this, name, help, labelNames);
  }

  // ---- internal accessors used by typed wrappers ----

  findEntry<T extends { labels: MetricLabels }>(
    state: T[],
    labels: MetricLabels,
    labelNames: string[],
  ): number {
    const key = this.keyFor(labels, labelNames);
    return state.findIndex((e) => this.keyFor(e.labels, labelNames) === key);
  }

  getCounter(name: string): CounterEntry[] {
    return this.counters.get(name)!;
  }

  getGauge(name: string): GaugeEntry[] {
    return this.gauges.get(name)!;
  }

  getHistogram(name: string): { bounds: number[]; entries: HistogramEntry[] } {
    return this.histograms.get(name)!;
  }

  private keyFor(labels: MetricLabels, labelNames: string[]): string {
    return labelNames.map((k) => `${k}="${labels[k]}"`).join(',');
  }

  /** Render all metrics in Prometheus text exposition format. */
  render(): string {
    const lines: string[] = [];

    for (const [name, entries] of this.counters) {
      lines.push(`# HELP ${name} ${name}`);
      lines.push(`# TYPE ${name} counter`);
      for (const e of entries) {
        const lbl = Object.entries(e.labels)
          .map(([k, v]) => `${k}="${v}"`)
          .join(',');
        lines.push(lbl ? `${name}{${lbl}} ${e.value}` : `${name} ${e.value}`);
      }
      lines.push('');
    }

    for (const [name, entries] of this.gauges) {
      lines.push(`# HELP ${name} ${name}`);
      lines.push(`# TYPE ${name} gauge`);
      for (const e of entries) {
        const lbl = Object.entries(e.labels)
          .map(([k, v]) => `${k}="${v}"`)
          .join(',');
        lines.push(lbl ? `${name}{${lbl}} ${e.value}` : `${name} ${e.value}`);
      }
      lines.push('');
    }

    for (const [name, { bounds, entries }] of this.histograms) {
      lines.push(`# HELP ${name} ${name}`);
      lines.push(`# TYPE ${name} histogram`);
      for (const e of entries) {
        const lblBase = Object.entries(e.labels)
          .map(([k, v]) => `${k}="${v}"`)
          .join(',');
        for (let b = 0; b < bounds.length; b++) {
          const leLabel = lblBase ? `${lblBase},le="${bounds[b]}"` : `le="${bounds[b]}"`;
          lines.push(`${name}_bucket{${leLabel}} ${e.buckets[b]}`);
        }
        const leLabel = lblBase ? `${lblBase},le="+Inf"` : `le="+Inf"`;
        lines.push(`${name}_bucket{${leLabel}} ${e.buckets[bounds.length]}`);
        lines.push(`${name}_sum{${lblBase}} ${e.sum}`);
        lines.push(`${name}_count{${lblBase}} ${e.count}`);
      }
      lines.push('');
    }

    return lines.join('\n');
  }
}

export const registry = new Registry();

// ---- Typed wrappers ----

export class Counter {
  reg: Registry;
  name: string;
  help: string;
  labelNames: string[];

  constructor(reg: Registry, name: string, help: string, labelNames: string[]) {
    this.reg = reg;
    this.name = name;
    this.help = help;
    this.labelNames = labelNames;
  }

  inc(labels: MetricLabels = {}, amount = 1): void {
    const state = this.reg.getCounter(this.name);
    const idx = this.reg.findEntry(state, labels, this.labelNames);
    if (idx === -1) {
      state.push({ labels, value: amount });
    } else {
      state[idx].value += amount;
    }
  }
}

export class Gauge {
  reg: Registry;
  name: string;
  help: string;
  labelNames: string[];

  constructor(reg: Registry, name: string, help: string, labelNames: string[]) {
    this.reg = reg;
    this.name = name;
    this.help = help;
    this.labelNames = labelNames;
  }

  set(labels: MetricLabels = {}, value: number): void {
    const state = this.reg.getGauge(this.name);
    const idx = this.reg.findEntry(state, labels, this.labelNames);
    if (idx === -1) {
      state.push({ labels, value });
    } else {
      state[idx].value = value;
    }
  }

  get(labels: MetricLabels = {}): number | undefined {
    const state = this.reg.getGauge(this.name);
    const idx = this.reg.findEntry(state, labels, this.labelNames);
    return idx === -1 ? undefined : state[idx].value;
  }
}

export class Histogram {
  reg: Registry;
  name: string;
  help: string;
  labelNames: string[];

  constructor(reg: Registry, name: string, help: string, labelNames: string[]) {
    this.reg = reg;
    this.name = name;
    this.help = help;
    this.labelNames = labelNames;
  }

  observe(labels: MetricLabels = {}, value: number): void {
    const state = this.reg.getHistogram(this.name);
    const idx = this.reg.findEntry(state.entries, labels, this.labelNames);
    if (idx === -1) {
      const buckets = new Array(state.bounds.length + 1).fill(0);
      for (let b = 0; b < state.bounds.length; b++) {
        if (value <= state.bounds[b]) buckets[b] = 1;
      }
      buckets[state.bounds.length] = 1; // +Inf always counts
      state.entries.push({ labels, buckets, sum: value, count: 1 });
    } else {
      const e = state.entries[idx];
      for (let b = 0; b < state.bounds.length; b++) {
        if (value <= state.bounds[b]) e.buckets[b] += 1;
      }
      e.buckets[state.bounds.length] += 1;
      e.sum += value;
      e.count += 1;
    }
  }
}

// ---- Metric instances (O1) ----

export const httpRequestsTotal = registry.counter(
  'prime_server_http_requests_total',
  'Total HTTP requests served by the Node runtime',
  ['method', 'route', 'status'],
);

export const httpRequestDuration = registry.histogram(
  'prime_server_http_request_duration_seconds',
  'HTTP request latency in seconds',
  LATENCY_BOUNDS,
  ['route'],
);

export const mailDeliveryTotal = registry.counter(
  'prime_server_mail_delivery_total',
  'Total mail delivery outcomes',
  ['outcome'],
);

export const mailRateLimitedTotal = registry.counter(
  'prime_server_mail_rate_limited_total',
  'Total rate-limit blocks by client IP',
  ['ip'],
);

export const diskUsageBytes = registry.gauge(
  'prime_server_disk_usage_bytes',
  'Bytes used under dataDir/mail',
);

export const dagSize = registry.gauge(
  'prime_server_dag_size',
  'Merkle DAG node count',
);

export const dagIntegrityValid = registry.gauge(
  'prime_server_dag_integrity_valid',
  'DAG integrity: 1 valid, 0 corrupt',
);

export const healthStatus = registry.gauge(
  'prime_server_health_status',
  'Health: 1 healthy, 0 unhealthy',
);
