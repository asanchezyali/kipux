/* Desktop screens: Dashboard, Transacciones, Budgets */
const { useState: useStateD } = React;

/* ======================= DASHBOARD ======================= */
function Dashboard({ go, projectName = "Hogar" }) {
  const D = window.DATA;
  const totalGasto = D.byCat.reduce((s, x) => s + x.v, 0);
  const ingresos = 4650000;
  const balance = 14790500;
  const ahorro = ingresos - totalGasto;

  const donutSegs = D.byCat.slice(0, 6).map(c => ({
    label: D.cats[c.cat].name, value: c.v, color: D.cats[c.cat].color,
  }));

  return (
    <div className="screen-enter" style={{ display: "flex", flexDirection: "column", gap: "var(--gap)" }}>
      {/* greeting */}
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 16 }}>
        <div>
          <div style={{ fontSize: 24, fontWeight: 600, letterSpacing: "-0.02em" }}>Hola, Valentina 👋</div>
          <div style={{ color: "var(--tx-2)", fontSize: 13.5, marginTop: 4 }}>Esto pasó en <b style={{ color: "var(--tx-1)" }}>{projectName}</b> durante junio.</div>
        </div>
        <div style={{ display: "flex", gap: 10 }}>
          <Segmented small options={["Mes", "Trimestre", "Año"]} value="Mes" onChange={() => {}} />
          <button className="btn btn-white" onClick={() => go("tx")}>+ Nuevo</button>
        </div>
      </div>

      {/* KPIs */}
      <div style={{ display: "grid", gridTemplateColumns: "repeat(4,1fr)", gap: "var(--gap)" }}>
        <Kpi label="Balance total" value={D.fmtK(balance)} delta="3,2%" deltaGood spark={[12,12.4,13,12.6,14,14.8]} />
        <Kpi label="Ingresos · jun" value={D.fmt(ingresos)} delta="0%" deltaGood spark={[4.2,4.2,4.5,4.2,4.65,4.65]} sparkColor="var(--accent)" />
        <Kpi label="Gastos · jun" value={D.fmt(totalGasto)} delta="34% vs may" deltaGood spark={[3.1,3.6,2.9,3.5,4.0,2.6]} sparkColor="var(--c-amber)" />
        <Kpi label="Ahorro neto" value={D.fmt(ahorro)} delta="meta 30%" deltaGood spark={[1.1,0.6,1.5,0.7,0.6,2.0]} sparkColor="var(--c-violet)" />
      </div>

      {/* charts row */}
      <div style={{ display: "grid", gridTemplateColumns: "1.6fr 1fr", gap: "var(--gap)" }}>
        <div className="card" style={{ padding: "var(--pad-card)" }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 4 }}>
            <div>
              <div className="eyebrow" style={{ marginBottom: 6 }}>Flujo mensual</div>
              <div style={{ fontSize: 17, fontWeight: 600 }}>Ingresos vs gastos</div>
            </div>
            <div style={{ display: "flex", gap: 14, fontSize: 12, color: "var(--tx-1)" }}>
              <span style={{ display: "flex", alignItems: "center", gap: 6 }}><span className="dot" style={{ background: "var(--accent)" }} />Ingreso</span>
              <span style={{ display: "flex", alignItems: "center", gap: 6 }}><span className="dot" style={{ background: "var(--c-amber)" }} />Gasto</span>
            </div>
          </div>
          <BarChart data={D.trend} h={196} />
        </div>

        <div className="card" style={{ padding: "var(--pad-card)" }}>
          <div className="eyebrow" style={{ marginBottom: 6 }}>Distribución · jun</div>
          <div style={{ fontSize: 17, fontWeight: 600, marginBottom: 14 }}>Gasto por categoría</div>
          <div style={{ display: "flex", gap: 18, alignItems: "center" }}>
            <Donut segments={donutSegs} size={150} thick={20} center={
              <div>
                <div className="num" style={{ fontSize: 17, fontWeight: 600 }}>{D.fmtK(totalGasto)}</div>
                <div style={{ fontSize: 10, color: "var(--tx-2)" }}>total</div>
              </div>
            } />
            <div style={{ display: "flex", flexDirection: "column", gap: 9, flex: 1, minWidth: 0 }}>
              {donutSegs.slice(0, 5).map((s, i) => (
                <div key={i} style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12 }}>
                  <span className="dot" style={{ background: s.color }} />
                  <span style={{ color: "var(--tx-1)", flex: 1, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{s.label}</span>
                  <span className="num" style={{ color: "var(--tx-2)", fontSize: 11.5 }}>{Math.round(s.value / totalGasto * 100)}%</span>
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>

      {/* alert + budgets + recent */}
      <div style={{ display: "grid", gridTemplateColumns: "1fr 1.4fr", gap: "var(--gap)" }}>
        {/* left: alert + mini budgets */}
        <div style={{ display: "flex", flexDirection: "column", gap: "var(--gap)" }}>
          <div className="card" style={{ padding: "var(--pad-card)", borderColor: "color-mix(in oklab, var(--neg) 32%, var(--line))" }}>
            <div style={{ display: "flex", gap: 12, alignItems: "flex-start" }}>
              <div style={{ fontSize: 20 }}>⚠️</div>
              <div>
                <div style={{ fontWeight: 600, fontSize: 14 }}>Ocio superó el presupuesto</div>
                <div style={{ color: "var(--tx-1)", fontSize: 12.5, marginTop: 4, lineHeight: 1.5 }}>
                  Vas <b className="num neg">112%</b> ($224.900 de $200.000). A este ritmo cerrarás junio en <b className="num">$268.000</b>.
                </div>
                <button className="btn btn-ghost" style={{ marginTop: 12, fontSize: 12, padding: "7px 12px" }} onClick={() => go("budgets")}>Ver presupuestos →</button>
              </div>
            </div>
          </div>
          <div className="card" style={{ padding: "var(--pad-card)" }}>
            <div className="eyebrow" style={{ marginBottom: 14 }}>Presupuestos · top</div>
            <div style={{ display: "flex", flexDirection: "column", gap: 14 }}>
              {D.budgets.slice(0, 4).map((b, i) => {
                const pct = Math.round(b.spent / b.budget * 100);
                return (
                  <div key={i}>
                    <div style={{ display: "flex", justifyContent: "space-between", fontSize: 12.5, marginBottom: 6 }}>
                      <span style={{ display: "flex", gap: 7, alignItems: "center" }}>{D.cats[b.cat].icon} {D.cats[b.cat].name}</span>
                      <span className="num" style={{ color: pct > 100 ? "var(--neg)" : "var(--tx-2)" }}>{pct}%</span>
                    </div>
                    <Progress pct={pct} color={D.cats[b.cat].color} />
                  </div>
                );
              })}
            </div>
          </div>
        </div>

        {/* right: recent tx */}
        <div className="card" style={{ padding: "var(--pad-card)" }}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 14 }}>
            <div className="eyebrow">Movimientos recientes</div>
            <button onClick={() => go("tx")} style={{ background: "none", border: "none", color: "var(--tx-1)", fontSize: 12, cursor: "pointer", fontWeight: 600 }}>Ver todos →</button>
          </div>
          <div style={{ display: "flex", flexDirection: "column" }}>
            {D.tx.slice(0, 6).map((t, i) => (
              <TxRow key={t.id} t={t} compact last={i === 5} />
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}

/* shared tx row */
function TxRow({ t, compact, last }) {
  const D = window.DATA;
  const m = D.members.find(x => x.id === t.who);
  const a = D.accounts.find(x => x.id === t.acc);
  return (
    <div style={{ display: "flex", alignItems: "center", gap: 12, padding: compact ? "9px 0" : "12px 4px",
      borderBottom: last ? "none" : "1px solid var(--line)" }}>
      <CatDot cat={t.cat} size={compact ? 30 : 34} />
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={{ fontSize: 13.5, fontWeight: 500, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{t.desc}</div>
        <div style={{ display: "flex", alignItems: "center", gap: 8, marginTop: 3, fontSize: 11.5, color: "var(--tx-2)" }}>
          <span>{a.icon} {a.name}</span>
          <span>·</span>
          <span>{t.date}</span>
          {t.flag && <FlagBadge flag={t.flag} />}
        </div>
      </div>
      {!compact && <Avatar m={m} size={22} />}
      <Money n={t.amount} className="" />
    </div>
  );
}

/* ======================= TRANSACCIONES ======================= */
function Transactions({ openQuick }) {
  const D = window.DATA;
  const [q, setQ] = useStateD("");
  const [cat, setCat] = useStateD("Todas");
  const [member, setMember] = useStateD("Todos");

  let rows = D.tx.filter(t => {
    if (q && !t.desc.toLowerCase().includes(q.toLowerCase())) return false;
    if (cat !== "Todas" && D.cats[t.cat].name !== cat) return false;
    if (member !== "Todos" && t.who !== member) return false;
    return true;
  });

  const Select = ({ value, onChange, children }) => (
    <select value={value} onChange={e => onChange(e.target.value)} style={{
      background: "var(--surface-0)", color: "var(--tx-1)", border: "1px solid var(--line)",
      borderRadius: 9, padding: "9px 12px", fontSize: 13, fontFamily: "var(--font-ui)", cursor: "pointer",
    }}>{children}</select>
  );

  return (
    <div className="screen-enter">
      <SectionHead eyebrow="Hogar · 142 movimientos" title="Transacciones"
        right={<div style={{ display: "flex", gap: 10 }}>
          <button className="btn btn-ghost">⬇ Exportar CSV</button>
          <button className="btn btn-white" onClick={openQuick}>+ Nueva</button>
        </div>} />

      {/* filters */}
      <div style={{ display: "flex", gap: 10, marginBottom: 16, flexWrap: "wrap" }}>
        <div style={{ position: "relative", flex: 1, minWidth: 200 }}>
          <span style={{ position: "absolute", left: 12, top: "50%", transform: "translateY(-50%)", color: "var(--tx-3)", fontSize: 13 }}>🔍</span>
          <input value={q} onChange={e => setQ(e.target.value)} placeholder="Buscar descripción…" style={{
            width: "100%", background: "var(--surface-0)", color: "var(--tx-0)", border: "1px solid var(--line)",
            borderRadius: 9, padding: "9px 12px 9px 34px", fontSize: 13, fontFamily: "var(--font-ui)", outline: "none",
          }} />
        </div>
        <Select value={cat} onChange={setCat}>
          <option>Todas</option>
          {Object.values(D.cats).map(c => <option key={c.name}>{c.name}</option>)}
        </Select>
        <Select value={member} onChange={setMember}>
          <option value="Todos">Todos</option>
          {D.members.map(m => <option key={m.id} value={m.id}>{m.name}</option>)}
        </Select>
      </div>

      {/* table */}
      <div className="card" style={{ overflow: "hidden" }}>
        <div style={{ display: "grid", gridTemplateColumns: "1.8fr 1fr 1fr 0.8fr 1fr", gap: 12, padding: "12px 18px",
          borderBottom: "1px solid var(--line)", fontSize: 10.5, letterSpacing: "0.12em", textTransform: "uppercase", color: "var(--tx-2)", fontWeight: 600 }}>
          <span>Concepto</span><span>Cuenta</span><span>Persona</span><span>Fecha</span><span style={{ textAlign: "right" }}>Monto</span>
        </div>
        {rows.map((t, i) => {
          const m = D.members.find(x => x.id === t.who);
          const a = D.accounts.find(x => x.id === t.acc);
          return (
            <div key={t.id} style={{ display: "grid", gridTemplateColumns: "1.8fr 1fr 1fr 0.8fr 1fr", gap: 12, padding: "13px 18px",
              alignItems: "center", borderBottom: i === rows.length - 1 ? "none" : "1px solid var(--line)", cursor: "pointer", transition: "background .12s" }}
              onMouseEnter={e => e.currentTarget.style.background = "var(--surface-2)"}
              onMouseLeave={e => e.currentTarget.style.background = "transparent"}>
              <div style={{ display: "flex", alignItems: "center", gap: 11, minWidth: 0 }}>
                <CatDot cat={t.cat} size={32} />
                <div style={{ minWidth: 0 }}>
                  <div style={{ fontSize: 13.5, fontWeight: 500, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>{t.desc}</div>
                  <div style={{ display: "flex", gap: 6, marginTop: 3, alignItems: "center" }}>
                    <span style={{ fontSize: 11, color: "var(--tx-2)" }}>{D.cats[t.cat].name}</span>
                    {t.flag && <FlagBadge flag={t.flag} />}
                  </div>
                </div>
              </div>
              <div style={{ fontSize: 12.5, color: "var(--tx-1)" }}>{a.icon} {a.name}</div>
              <div style={{ display: "flex", alignItems: "center", gap: 7 }}><Avatar m={m} size={22} /><span style={{ fontSize: 12.5, color: "var(--tx-1)" }}>{m.name}</span></div>
              <div className="num" style={{ fontSize: 12, color: "var(--tx-2)" }}>{t.date}</div>
              <div style={{ textAlign: "right" }}><Money n={t.amount} /></div>
            </div>
          );
        })}
        {rows.length === 0 && <div style={{ padding: 40, textAlign: "center", color: "var(--tx-2)", fontSize: 13 }}>Sin resultados</div>}
      </div>
    </div>
  );
}

/* ======================= BUDGETS ======================= */
function Budgets() {
  const D = window.DATA;
  const totalBudget = D.budgets.reduce((s, b) => s + b.budget, 0);
  const totalSpent = D.budgets.reduce((s, b) => s + b.spent, 0);
  const pct = Math.round(totalSpent / totalBudget * 100);
  const daysLeft = 25;

  return (
    <div className="screen-enter">
      <SectionHead eyebrow="Junio 2026 · quedan 25 días" title="Presupuestos"
        right={<button className="btn btn-white">+ Nuevo presupuesto</button>} />

      {/* overview */}
      <div className="card" style={{ padding: "26px var(--pad-card)", marginBottom: "var(--gap)", display: "grid", gridTemplateColumns: "1.2fr 1fr 1fr", gap: 28, alignItems: "center" }}>
        <div>
          <div className="eyebrow" style={{ marginBottom: 10 }}>Gastado este mes</div>
          <div style={{ display: "flex", alignItems: "baseline", gap: 10 }}>
            <span className="num" style={{ fontSize: 34, fontWeight: 600, letterSpacing: "-0.02em" }}>{D.fmt(totalSpent)}</span>
            <span className="num" style={{ color: "var(--tx-2)", fontSize: 15 }}>/ {D.fmt(totalBudget)}</span>
          </div>
          <div style={{ marginTop: 14, maxWidth: 380 }}>
            <Progress pct={pct} color="var(--accent)" h={9} />
            <div style={{ display: "flex", justifyContent: "space-between", marginTop: 8, fontSize: 12, color: "var(--tx-2)" }}>
              <span className="num">{pct}% usado</span>
              <span className="num">Disponible {D.fmt(totalBudget - totalSpent)}</span>
            </div>
          </div>
        </div>
        <div style={{ borderLeft: "1px solid var(--line)", paddingLeft: 28 }}>
          <div className="eyebrow" style={{ marginBottom: 8 }}>Proyección fin de mes</div>
          <div className="num" style={{ fontSize: 22, fontWeight: 600 }}>{D.fmt(4180000)}</div>
          <div style={{ fontSize: 12, color: "var(--pos)", marginTop: 6 }}>↓ Dentro del presupuesto</div>
        </div>
        <div style={{ borderLeft: "1px solid var(--line)", paddingLeft: 28 }}>
          <div className="eyebrow" style={{ marginBottom: 8 }}>Ritmo diario</div>
          <div className="num" style={{ fontSize: 22, fontWeight: 600 }}>{D.fmt(139400)}</div>
          <div style={{ fontSize: 12, color: "var(--tx-2)", marginTop: 6 }}>{daysLeft} días restantes</div>
        </div>
      </div>

      {/* category cards */}
      <div style={{ display: "grid", gridTemplateColumns: "repeat(3,1fr)", gap: "var(--gap)" }}>
        {D.budgets.map((b, i) => {
          const p = Math.round(b.spent / b.budget * 100);
          const over = p > 100;
          const near = p >= 85 && p <= 100;
          const c = D.cats[b.cat];
          return (
            <div key={i} className="card" style={{ padding: "var(--pad-card)",
              borderColor: over ? "color-mix(in oklab, var(--neg) 35%, var(--line))" : "var(--line)" }}>
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", marginBottom: 16 }}>
                <div style={{ display: "flex", gap: 11, alignItems: "center" }}>
                  <CatDot cat={b.cat} size={36} />
                  <div>
                    <div style={{ fontSize: 14, fontWeight: 600 }}>{c.name}</div>
                    <div className="num" style={{ fontSize: 11.5, color: "var(--tx-2)", marginTop: 2 }}>{p}% usado</div>
                  </div>
                </div>
                {over && <Chip color="var(--neg)">Excedido</Chip>}
                {near && <Chip color="var(--warn)">Cerca</Chip>}
              </div>
              <Progress pct={p} color={c.color} h={8} />
              <div style={{ display: "flex", justifyContent: "space-between", marginTop: 12, fontSize: 13 }}>
                <span className="num" style={{ fontWeight: 600 }}>{D.fmt(b.spent)}</span>
                <span className="num" style={{ color: "var(--tx-2)" }}>de {D.fmt(b.budget)}</span>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}

Object.assign(window, { Dashboard, Transactions, Budgets, TxRow });
