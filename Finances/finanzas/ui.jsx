/* Shared UI + charts. Exports to window. Dark, multicolor data-viz. */
const { useState, useRef, useEffect } = React;

/* ---------- primitives ---------- */
function Avatar({ m, size = 24 }) {
  return (
    <div title={m.name} style={{
      width: size, height: size, borderRadius: "50%", flex: "none",
      display: "grid", placeItems: "center", fontWeight: 700,
      fontSize: size * 0.4, color: "#0b0b0d",
      background: m.color, border: "1.5px solid var(--bg)",
    }}>{m.initials}</div>
  );
}

function CatDot({ cat, size = 30 }) {
  const c = DATA.cats[cat];
  return (
    <div style={{
      width: size, height: size, borderRadius: "30%", flex: "none",
      display: "grid", placeItems: "center", fontSize: size * 0.5,
      background: `color-mix(in oklab, ${c.color} 18%, var(--surface-2))`,
      border: `1px solid color-mix(in oklab, ${c.color} 35%, transparent)`,
    }}>{c.icon}</div>
  );
}

function Money({ n, className = "", big = false }) {
  const cls = n < 0 ? "neg" : (n > 0 ? "pos" : "");
  return <span className={`num ${cls} ${className}`} style={big ? { fontSize: "inherit" } : {}}>
    {n > 0 ? "+" : ""}{DATA.fmt(n)}
  </span>;
}

function Chip({ children, color }) {
  return <span className="chip" style={color ? { borderColor: `color-mix(in oklab, ${color} 40%, transparent)`, color } : {}}>
    {color && <span className="dot" style={{ background: color }} />}
    {children}
  </span>;
}

/* flag badge for tx (voz / recibo / recurrente) */
function FlagBadge({ flag }) {
  if (!flag) return null;
  const map = {
    voz:        { t: "Voz",        i: "🎙", c: "var(--c-violet)" },
    recibo:     { t: "Recibo",     i: "📸", c: "var(--c-teal)" },
    recurrente: { t: "Recurrente", i: "↻",  c: "var(--c-blue)" },
  };
  const f = map[flag];
  return <span className="chip" style={{ fontSize: 10.5, padding: "2px 7px", borderColor: `color-mix(in oklab, ${f.c} 38%, transparent)`, color: f.c }}>
    <span style={{ fontSize: 10 }}>{f.i}</span>{f.t}
  </span>;
}

/* ---------- KPI card ---------- */
function Kpi({ label, value, delta, deltaGood, spark, sparkColor = "var(--accent)" }) {
  return (
    <div className="card" style={{ padding: "var(--pad-card)", display: "flex", flexDirection: "column", gap: 10, minWidth: 0 }}>
      <div className="eyebrow">{label}</div>
      <div className="num" style={{ fontSize: 26, fontWeight: 600, letterSpacing: "-0.02em" }}>{value}</div>
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
        {delta != null && (
          <span className="num" style={{ fontSize: 12, fontWeight: 600, color: deltaGood ? "var(--pos)" : "var(--neg)" }}>
            {deltaGood ? "↑" : "↓"} {delta}
          </span>
        )}
        {spark && <Sparkline data={spark} color={sparkColor} w={84} h={26} />}
      </div>
    </div>
  );
}

/* ---------- sparkline ---------- */
function Sparkline({ data, color = "var(--accent)", w = 80, h = 24, fill = true }) {
  const min = Math.min(...data), max = Math.max(...data);
  const rng = max - min || 1;
  const pts = data.map((v, i) => [
    (i / (data.length - 1)) * w,
    h - 2 - ((v - min) / rng) * (h - 4),
  ]);
  const line = pts.map((p, i) => `${i ? "L" : "M"}${p[0].toFixed(1)},${p[1].toFixed(1)}`).join(" ");
  const area = `${line} L${w},${h} L0,${h} Z`;
  const id = "sg" + Math.round(w + h + data[0]);
  return (
    <svg width={w} height={h} style={{ display: "block", overflow: "visible" }}>
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor={color} stopOpacity="0.28" />
          <stop offset="1" stopColor={color} stopOpacity="0" />
        </linearGradient>
      </defs>
      {fill && <path d={area} fill={`url(#${id})`} />}
      <path d={line} fill="none" stroke={color} strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round" />
      <circle cx={pts[pts.length - 1][0]} cy={pts[pts.length - 1][1]} r="2.4" fill={color} />
    </svg>
  );
}

/* ---------- bar chart (multicolor, like reference) ---------- */
function BarChart({ data, h = 200 }) {
  // data: [{m, gasto, ingreso}]
  const max = Math.max(...data.flatMap(d => [d.gasto, d.ingreso]));
  return (
    <div style={{ display: "flex", alignItems: "flex-end", gap: 0, height: h, paddingTop: 8 }}>
      {data.map((d, i) => (
        <div key={i} style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", gap: 8, height: "100%" }}>
          <div style={{ flex: 1, display: "flex", alignItems: "flex-end", gap: 5, width: "100%", justifyContent: "center" }}>
            <Bar v={d.ingreso} max={max} color="var(--accent)" />
            <Bar v={d.gasto} max={max} color="var(--c-amber)" />
          </div>
          <div style={{ fontSize: 11, color: "var(--tx-2)" }}>{d.m}</div>
        </div>
      ))}
    </div>
  );
}
function Bar({ v, max, color }) {
  const [hover, setHover] = useState(false);
  const pct = (v / max) * 100;
  return (
    <div
      onMouseEnter={() => setHover(true)} onMouseLeave={() => setHover(false)}
      style={{ position: "relative", width: 16, height: `${pct}%`, borderRadius: "5px 5px 2px 2px",
        background: hover ? color : `color-mix(in oklab, ${color} 78%, transparent)`,
        transition: "background .15s, transform .15s", transform: hover ? "scaleY(1.02)" : "none", transformOrigin: "bottom" }}>
      {hover && (
        <div className="num" style={{ position: "absolute", bottom: "calc(100% + 6px)", left: "50%", transform: "translateX(-50%)",
          background: "var(--surface-3)", border: "1px solid var(--line-2)", borderRadius: 6, padding: "3px 7px",
          fontSize: 10.5, whiteSpace: "nowrap", zIndex: 5 }}>
          ${(v).toLocaleString("es-CO")}K
        </div>
      )}
    </div>
  );
}

/* ---------- area chart (two series, smooth) ---------- */
function AreaChart({ data, keys, colors, h = 220, fmtY }) {
  // data: array of objects; keys: [k1,k2]; colors: [c1,c2]
  const W = 560, H = h, pl = 6, pr = 6, pt = 10, pb = 24;
  const all = data.flatMap(d => keys.map(k => d[k]));
  const max = Math.max(...all) * 1.1, min = 0;
  const x = i => pl + (i / (data.length - 1)) * (W - pl - pr);
  const y = v => pt + (1 - (v - min) / (max - min)) * (H - pt - pb);
  const path = (k, close) => {
    const pts = data.map((d, i) => [x(i), y(d[k])]);
    let p = pts.map((pt2, i) => `${i ? "L" : "M"}${pt2[0].toFixed(1)},${pt2[1].toFixed(1)}`).join(" ");
    if (close) p += ` L${x(data.length - 1)},${H - pb} L${x(0)},${H - pb} Z`;
    return p;
  };
  const grid = [0.25, 0.5, 0.75, 1].map(f => pt + f * (H - pt - pb));
  return (
    <svg viewBox={`0 0 ${W} ${H}`} width="100%" height={h} style={{ display: "block" }}>
      <defs>
        {keys.map((k, i) => (
          <linearGradient key={k} id={`ag${i}`} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0" stopColor={colors[i]} stopOpacity={i === 0 ? 0.06 : 0.22} />
            <stop offset="1" stopColor={colors[i]} stopOpacity="0" />
          </linearGradient>
        ))}
      </defs>
      {grid.map((gy, i) => <line key={i} x1={pl} x2={W - pr} y1={gy} y2={gy} stroke="var(--line)" strokeWidth="1" />)}
      {keys.map((k, i) => <path key={"a" + k} d={path(k, true)} fill={`url(#ag${i})`} />)}
      {keys.map((k, i) => <path key={"l" + k} d={path(k, false)} fill="none" stroke={colors[i]} strokeWidth="2" strokeLinejoin="round" strokeLinecap="round" />)}
      {data.map((d, i) => i % 1 === 0 && (
        <text key={i} x={x(i)} y={H - 7} fill="var(--tx-2)" fontSize="10.5" textAnchor="middle" fontFamily="var(--font-ui)">{d.m}</text>
      ))}
    </svg>
  );
}

/* ---------- donut ---------- */
function Donut({ segments, size = 168, thick = 22, center }) {
  // segments: [{label, value, color}]
  const total = segments.reduce((s, x) => s + x.value, 0);
  const r = (size - thick) / 2;
  const C = 2 * Math.PI * r;
  let acc = 0;
  return (
    <div style={{ position: "relative", width: size, height: size, flex: "none" }}>
      <svg width={size} height={size} style={{ transform: "rotate(-90deg)" }}>
        <circle cx={size / 2} cy={size / 2} r={r} fill="none" stroke="var(--surface-2)" strokeWidth={thick} />
        {segments.map((s, i) => {
          const frac = s.value / total;
          const dash = `${frac * C} ${C}`;
          const off = -acc * C;
          acc += frac;
          return <circle key={i} cx={size / 2} cy={size / 2} r={r} fill="none"
            stroke={s.color} strokeWidth={thick} strokeDasharray={dash} strokeDashoffset={off}
            strokeLinecap="butt" style={{ transition: "stroke-dasharray .4s" }} />;
        })}
      </svg>
      {center && <div style={{ position: "absolute", inset: 0, display: "grid", placeItems: "center", textAlign: "center" }}>{center}</div>}
    </div>
  );
}

/* ---------- progress bar (budget) ---------- */
function Progress({ pct, color, h = 7 }) {
  const over = pct > 100;
  return (
    <div style={{ height: h, borderRadius: 99, background: "var(--surface-3)", overflow: "hidden" }}>
      <div style={{ width: `${Math.min(pct, 100)}%`, height: "100%", borderRadius: 99,
        background: over ? "var(--neg)" : color, transition: "width .5s ease" }} />
    </div>
  );
}

/* ---------- segmented control / tabs ---------- */
function Segmented({ options, value, onChange, small }) {
  return (
    <div style={{ display: "inline-flex", padding: 3, gap: 2, background: "var(--surface-0)", border: "1px solid var(--line)", borderRadius: 999 }}>
      {options.map(o => {
        const val = typeof o === "string" ? o : o.v;
        const lbl = typeof o === "string" ? o : o.l;
        const active = val === value;
        return (
          <button key={val} onClick={() => onChange(val)} style={{
            border: "none", cursor: "pointer", borderRadius: 999, padding: small ? "5px 11px" : "7px 14px",
            fontSize: small ? 12 : 13, fontWeight: 600, transition: "all .15s",
            background: active ? "var(--surface-3)" : "transparent",
            color: active ? "var(--tx-0)" : "var(--tx-2)",
            boxShadow: active ? "0 1px 0 rgba(255,255,255,0.05) inset" : "none",
          }}>{lbl}</button>
        );
      })}
    </div>
  );
}

/* ---------- section header ---------- */
function SectionHead({ eyebrow, title, right }) {
  return (
    <div style={{ display: "flex", alignItems: "flex-end", justifyContent: "space-between", gap: 16, marginBottom: 18 }}>
      <div>
        {eyebrow && <div className="eyebrow" style={{ marginBottom: 8 }}>{eyebrow}</div>}
        <div style={{ fontSize: 22, fontWeight: 600, letterSpacing: "-0.02em" }}>{title}</div>
      </div>
      {right}
    </div>
  );
}

Object.assign(window, {
  Avatar, CatDot, Money, Chip, FlagBadge, Kpi, Sparkline,
  BarChart, AreaChart, Donut, Progress, Segmented, SectionHead,
});
