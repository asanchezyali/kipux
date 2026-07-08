/* Desktop screens: Inversiones, Monthly Review wizard */
const { useState: useStateI } = React;

const ASSET_LABEL = { stock: "Acciones", crypto: "Cripto", fixed: "Renta fija", biz: "Negocio" };
const ASSET_COLOR = { stock: "var(--c-blue)", crypto: "var(--c-amber)", fixed: "var(--c-teal)", biz: "var(--c-violet)" };

/* ======================= INVERSIONES ======================= */
function Investments({ openReview }) {
  const D = window.DATA;
  const totalValue = D.investments.reduce((s, x) => s + x.value, 0);
  const totalBasis = D.investments.reduce((s, x) => s + x.basis, 0);
  const gain = totalValue - totalBasis;
  const roi = (gain / totalBasis) * 100;

  const byType = {};
  D.investments.forEach(x => { byType[x.type] = (byType[x.type] || 0) + x.value; });
  const donutSegs = Object.entries(byType).map(([k, v]) => ({ label: ASSET_LABEL[k], value: v, color: ASSET_COLOR[k] }));

  return (
    <div className="screen-enter" style={{ display: "flex", flexDirection: "column", gap: "var(--gap)" }}>
      <SectionHead eyebrow="Hogar · 4 posiciones" title="Inversiones"
        right={<div style={{ display: "flex", gap: 10 }}>
          <button className="btn btn-ghost" onClick={openReview}>📅 Monthly Review</button>
          <button className="btn btn-white">+ Posición</button>
        </div>} />

      {/* KPIs */}
      <div style={{ display: "grid", gridTemplateColumns: "repeat(4,1fr)", gap: "var(--gap)" }}>
        <Kpi label="Valor de mercado" value={D.fmtK(totalValue)} delta="hoy" deltaGood spark={[14,16.9,19.4,21.2,24.1,26.2]} />
        <Kpi label="Aportes (cost basis)" value={D.fmtK(totalBasis)} delta="acumulado" deltaGood spark={[14,16.5,18.5,20,22.5,22.5]} sparkColor="var(--tx-2)" />
        <Kpi label="Ganancia" value={D.fmt(gain)} delta={`+${roi.toFixed(1)}% ROI`} deltaGood spark={[0,0.4,0.9,1.2,1.6,3.7]} sparkColor="var(--pos)" />
        <Kpi label="XIRR (anualizado)" value="18,4%" delta="vs SPY 12,1%" deltaGood spark={[8,11,14,15,17,18.4]} sparkColor="var(--c-violet)" />
      </div>

      {/* area + donut */}
      <div style={{ display: "grid", gridTemplateColumns: "1.7fr 1fr", gap: "var(--gap)" }}>
        <div className="card" style={{ padding: "var(--pad-card)" }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 10 }}>
            <div>
              <div className="eyebrow" style={{ marginBottom: 6 }}>Últimos 7 meses</div>
              <div style={{ fontSize: 17, fontWeight: 600 }}>Aportes vs valor de mercado</div>
            </div>
            <div style={{ display: "flex", gap: 14, fontSize: 12, color: "var(--tx-1)" }}>
              <span style={{ display: "flex", alignItems: "center", gap: 6 }}><span className="dot" style={{ background: "var(--pos)" }} />Valor</span>
              <span style={{ display: "flex", alignItems: "center", gap: 6 }}><span className="dot" style={{ background: "var(--tx-2)" }} />Aportes</span>
            </div>
          </div>
          <AreaChart data={D.invSeries} keys={["aportes", "valor"]} colors={["var(--tx-2)", "var(--pos)"]} h={210} />
        </div>

        <div className="card" style={{ padding: "var(--pad-card)" }}>
          <div className="eyebrow" style={{ marginBottom: 6 }}>Diversificación</div>
          <div style={{ fontSize: 17, fontWeight: 600, marginBottom: 16 }}>Por tipo de activo</div>
          <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: 18 }}>
            <Donut segments={donutSegs} size={158} thick={22} center={
              <div>
                <div className="num" style={{ fontSize: 16, fontWeight: 600 }}>{D.fmtK(totalValue)}</div>
                <div style={{ fontSize: 10, color: "var(--tx-2)" }}>total</div>
              </div>
            } />
            <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: "10px 18px", width: "100%" }}>
              {donutSegs.map((s, i) => (
                <div key={i} style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12 }}>
                  <span className="dot" style={{ background: s.color }} />
                  <span style={{ color: "var(--tx-1)", flex: 1 }}>{s.label}</span>
                  <span className="num" style={{ color: "var(--tx-2)", fontSize: 11.5 }}>{Math.round(s.value / totalValue * 100)}%</span>
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>

      {/* positions table */}
      <div className="card" style={{ overflow: "hidden" }}>
        <div style={{ display: "grid", gridTemplateColumns: "1.6fr 1fr 1fr 1fr 0.9fr", gap: 12, padding: "12px 18px",
          borderBottom: "1px solid var(--line)", fontSize: 10.5, letterSpacing: "0.12em", textTransform: "uppercase", color: "var(--tx-2)", fontWeight: 600 }}>
          <span>Posición</span><span>Aportes</span><span>Valor hoy</span><span>Ganancia</span><span style={{ textAlign: "right" }}>ROI</span>
        </div>
        {D.investments.map((x, i) => {
          const g = x.value - x.basis;
          const r = (g / x.basis) * 100;
          return (
            <div key={x.id} style={{ display: "grid", gridTemplateColumns: "1.6fr 1fr 1fr 1fr 0.9fr", gap: 12, padding: "14px 18px",
              alignItems: "center", borderBottom: i === D.investments.length - 1 ? "none" : "1px solid var(--line)", cursor: "pointer", transition: "background .12s" }}
              onMouseEnter={e => e.currentTarget.style.background = "var(--surface-2)"}
              onMouseLeave={e => e.currentTarget.style.background = "transparent"}>
              <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
                <div style={{ width: 36, height: 36, borderRadius: 10, display: "grid", placeItems: "center", fontSize: 18,
                  background: `color-mix(in oklab, ${ASSET_COLOR[x.type]} 16%, var(--surface-2))`,
                  border: `1px solid color-mix(in oklab, ${ASSET_COLOR[x.type]} 32%, transparent)` }}>{x.icon}</div>
                <div>
                  <div style={{ fontSize: 14, fontWeight: 600 }}>{x.name}</div>
                  <div style={{ fontSize: 11.5, color: "var(--tx-2)", marginTop: 2, display: "flex", gap: 6, alignItems: "center" }}>
                    {x.platform}
                    {x.src === "manual" && <span style={{ color: "var(--warn)" }}>· manual</span>}
                    {x.src === "auto" && <span style={{ color: "var(--pos)" }}>· auto</span>}
                  </div>
                </div>
              </div>
              <div className="num" style={{ fontSize: 13, color: "var(--tx-1)" }}>{D.fmt(x.basis)}</div>
              <div className="num" style={{ fontSize: 13, fontWeight: 600 }}>{D.fmt(x.value)}</div>
              <div className="num" style={{ fontSize: 13, color: g >= 0 ? "var(--pos)" : "var(--neg)" }}>{g >= 0 ? "+" : ""}{D.fmt(g)}</div>
              <div style={{ textAlign: "right" }}>
                <span className="chip num" style={{ color: r >= 0 ? "var(--pos)" : "var(--neg)", borderColor: `color-mix(in oklab, ${r >= 0 ? "var(--pos)" : "var(--neg)"} 35%, transparent)` }}>
                  {r >= 0 ? "↑" : "↓"} {Math.abs(r).toFixed(1)}%
                </span>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}

/* ======================= MONTHLY REVIEW (modal wizard) ======================= */
function MonthlyReview({ onClose }) {
  const D = window.DATA;
  const [confirmed, setConfirmed] = useStateI({});
  const items = D.investments;
  const doneCount = Object.values(confirmed).filter(Boolean).length;

  return (
    <div onClick={onClose} style={{ position: "absolute", inset: 0, background: "rgba(0,0,0,0.6)", backdropFilter: "blur(4px)",
      display: "grid", placeItems: "center", zIndex: 40, padding: 30 }}>
      <div onClick={e => e.stopPropagation()} className="card screen-enter" style={{ width: 560, maxHeight: "100%", display: "flex", flexDirection: "column",
        background: "var(--surface-1)", overflow: "hidden" }}>
        {/* header */}
        <div style={{ padding: "20px 24px", borderBottom: "1px solid var(--line)", display: "flex", justifyContent: "space-between", alignItems: "flex-start" }}>
          <div>
            <div className="eyebrow" style={{ marginBottom: 7 }}>Cierre mensual</div>
            <div style={{ fontSize: 19, fontWeight: 600 }}>Monthly Review · Junio 2026</div>
            <div style={{ fontSize: 12.5, color: "var(--tx-2)", marginTop: 5 }}>Confirma el valor de cada posición para registrar el snapshot.</div>
          </div>
          <button onClick={onClose} className="btn btn-icon btn-ghost" style={{ fontSize: 15 }}>✕</button>
        </div>

        {/* progress */}
        <div style={{ padding: "14px 24px", borderBottom: "1px solid var(--line)", display: "flex", alignItems: "center", gap: 14 }}>
          <div style={{ flex: 1 }}><Progress pct={doneCount / items.length * 100} color="var(--accent)" h={6} /></div>
          <span className="num" style={{ fontSize: 12, color: "var(--tx-2)" }}>{doneCount}/{items.length}</span>
        </div>

        {/* list */}
        <div className="scroll" style={{ padding: 16, display: "flex", flexDirection: "column", gap: 10, overflowY: "auto" }}>
          {items.map(x => {
            const ok = confirmed[x.id];
            const auto = x.src !== "manual";
            return (
              <div key={x.id} style={{ border: `1px solid ${ok ? "color-mix(in oklab, var(--accent) 40%, transparent)" : "var(--line)"}`,
                borderRadius: "var(--r-sm)", padding: 14, background: ok ? "var(--accent-soft)" : "var(--surface-0)", transition: "all .2s" }}>
                <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
                  <div style={{ width: 34, height: 34, borderRadius: 9, display: "grid", placeItems: "center", fontSize: 17,
                    background: `color-mix(in oklab, ${ASSET_COLOR[x.type]} 16%, var(--surface-2))` }}>{x.icon}</div>
                  <div style={{ flex: 1 }}>
                    <div style={{ fontSize: 14, fontWeight: 600 }}>{x.name}</div>
                    <div style={{ fontSize: 11.5, color: "var(--tx-2)", marginTop: 2 }}>{x.platform}</div>
                  </div>
                  <div style={{ textAlign: "right" }}>
                    <div className="num" style={{ fontSize: 15, fontWeight: 600 }}>{D.fmt(x.value)}</div>
                    <div style={{ fontSize: 10.5, color: auto ? "var(--pos)" : "var(--warn)", marginTop: 2 }}>
                      {x.src === "auto" ? "Auto · API ✓" : x.src === "calc" ? "Calculado ✓" : "Manual ⚠"}
                    </div>
                  </div>
                </div>
                {auto ? (
                  <button onClick={() => setConfirmed(c => ({ ...c, [x.id]: !c[x.id] }))}
                    className={ok ? "btn btn-accent" : "btn btn-ghost"} style={{ width: "100%", marginTop: 12, fontSize: 12.5 }}>
                    {ok ? "✓ Confirmado" : "Confirmar valor"}
                  </button>
                ) : (
                  <div style={{ display: "flex", gap: 8, marginTop: 12 }}>
                    <button onClick={() => setConfirmed(c => ({ ...c, [x.id]: true }))} className="btn btn-ghost" style={{ flex: 1, fontSize: 12 }}>🎙 Dictar</button>
                    <button onClick={() => setConfirmed(c => ({ ...c, [x.id]: true }))} className="btn btn-ghost" style={{ flex: 1, fontSize: 12 }}>📸 Foto</button>
                    <button onClick={() => setConfirmed(c => ({ ...c, [x.id]: true }))} className="btn btn-ghost" style={{ flex: 1, fontSize: 12 }}>⌨️ Teclear</button>
                  </div>
                )}
              </div>
            );
          })}
        </div>

        {/* footer */}
        <div style={{ padding: "16px 24px", borderTop: "1px solid var(--line)", display: "flex", justifyContent: "space-between", alignItems: "center", gap: 12 }}>
          <span style={{ fontSize: 12.5, color: "var(--tx-2)" }}>¿Aportes o retiros este mes? <button style={{ background: "none", border: "none", color: "var(--accent)", cursor: "pointer", fontWeight: 600, fontSize: 12.5 }}>Registrar →</button></span>
          <button className="btn btn-white" disabled={doneCount < items.length} style={{ opacity: doneCount < items.length ? 0.5 : 1 }}
            onClick={onClose}>Guardar snapshot</button>
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { Investments, MonthlyReview });
