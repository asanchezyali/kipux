/* Mock data — español, COP. Proyecto colaborativo "Hogar".
   Todo en window.DATA para compartir entre scripts. */
(function () {
  const cats = {
    mercado:    { name: "Mercado",       icon: "🛒", color: "var(--c-blue)" },
    restaurant: { name: "Restaurantes",  icon: "🍽", color: "var(--c-amber)" },
    transporte: { name: "Transporte",    icon: "🚗", color: "var(--c-violet)" },
    hogar:      { name: "Hogar",         icon: "🏠", color: "var(--c-teal)" },
    ocio:       { name: "Ocio",          icon: "🎬", color: "var(--c-pink)" },
    salud:      { name: "Salud",         icon: "💊", color: "var(--c-red)" },
    servicios:  { name: "Servicios",     icon: "💡", color: "var(--c-lime)" },
    ingreso:    { name: "Nómina",        icon: "💸", color: "var(--pos)" },
  };

  const members = [
    { id: "u1", name: "Valentina", initials: "VC", color: "var(--c-violet)", role: "owner" },
    { id: "u2", name: "Andrés",    initials: "AM", color: "var(--c-blue)",   role: "editor" },
  ];

  // superset de personas (para proyectos con más colaboradores)
  const people = [
    ...members,
    { id: "u3", name: "Camila", initials: "CG", color: "var(--c-teal)", role: "viewer" },
  ];

  // proyectos (la cuenta puede tener varios)
  const projects = [
    { id: "p1", name: "Hogar",          icon: "🏠", color: "var(--c-violet)", currency: "COP", memberIds: ["u1", "u2"],       role: "owner",  balance: 14790500, delta: "3,2%", deltaGood: true,  spent: 2640000, budget: 3650000, spark: [12, 12.4, 13, 12.6, 14, 14.8] },
    { id: "p2", name: "Viaje a Europa", icon: "✈️", color: "var(--c-blue)",   currency: "EUR", memberIds: ["u1", "u2", "u3"], role: "editor", balance: 8200000,  delta: "12%",  deltaGood: false, spent: 5120000, budget: 12000000, spark: [12, 11, 10.4, 9.6, 9, 8.2] },
    { id: "p3", name: "Personal",       icon: "👤", color: "var(--c-teal)",   currency: "COP", memberIds: ["u1"],             role: "owner",  balance: 3420000,  delta: "1,1%", deltaGood: true,  spent: 1281000, budget: 2000000,  spark: [3, 3.1, 3.0, 3.2, 3.3, 3.42] },
  ];

  const accounts = [
    { id: "a1", name: "Bancolombia", type: "bank",    icon: "🏦", balance: 4820000 },
    { id: "a2", name: "Nu",          type: "card",    icon: "💳", balance: 1130500 },
    { id: "a3", name: "Efectivo",    type: "cash",    icon: "👛", balance: 240000 },
    { id: "a4", name: "Ahorro",      type: "savings", icon: "🐷", balance: 8600000 },
  ];

  // transactions (más recientes primero)
  const tx = [
    { id: "t1",  cat: "mercado",    desc: "Éxito — mercado semanal", acc: "a2", who: "u1", amount: -184300, date: "Hoy, 11:24", flag: null },
    { id: "t2",  cat: "ingreso",    desc: "Nómina mayo",            acc: "a1", who: "u2", amount: 4200000,  date: "Hoy, 08:00", flag: null },
    { id: "t3",  cat: "restaurant", desc: "Almuerzo — Crepes",      acc: "a3", who: "u2", amount: -38000,   date: "Ayer, 13:40", flag: "voz" },
    { id: "t4",  cat: "transporte", desc: "Gasolina",               acc: "a2", who: "u1", amount: -120000,  date: "Ayer, 09:12", flag: null },
    { id: "t5",  cat: "servicios",  desc: "Internet — Claro",       acc: "a1", who: "u1", amount: -95900,   date: "3 jun", flag: "recurrente" },
    { id: "t6",  cat: "ocio",       desc: "Netflix",                acc: "a2", who: "u2", amount: -44900,   date: "2 jun", flag: "recurrente" },
    { id: "t7",  cat: "mercado",    desc: "D1 — snacks",            acc: "a3", who: "u2", amount: -27600,   date: "2 jun", flag: "recibo" },
    { id: "t8",  cat: "salud",      desc: "Farmacia Cruz Verde",    acc: "a2", who: "u1", amount: -64200,   date: "1 jun", flag: "recibo" },
    { id: "t9",  cat: "hogar",      desc: "Arriendo",               acc: "a1", who: "u1", amount: -1650000, date: "1 jun", flag: "recurrente" },
    { id: "t10", cat: "restaurant", desc: "Cena — Andrés Carne",    acc: "a2", who: "u2", amount: -156000,  date: "31 may", flag: null },
    { id: "t11", cat: "transporte", desc: "Uber x3",                acc: "a2", who: "u1", amount: -41200,   date: "30 may", flag: null },
    { id: "t12", cat: "servicios",  desc: "Energía — EPM",          acc: "a1", who: "u1", amount: -132400,  date: "29 may", flag: null },
  ];

  // budgets mensuales (gastado vs presupuesto)
  const budgets = [
    { cat: "mercado",    budget: 700000,  spent: 612300 },
    { cat: "restaurant", budget: 400000,  spent: 388000 },
    { cat: "transporte", budget: 300000,  spent: 161200 },
    { cat: "hogar",      budget: 1700000, spent: 1650000 },
    { cat: "ocio",       budget: 200000,  spent: 224900 },
    { cat: "servicios",  budget: 350000,  spent: 328300 },
  ];

  // serie de gasto últimos 6 meses (en miles)
  const trend = [
    { m: "Ene", gasto: 3120, ingreso: 4200 },
    { m: "Feb", gasto: 3680, ingreso: 4200 },
    { m: "Mar", gasto: 2940, ingreso: 4500 },
    { m: "Abr", gasto: 3520, ingreso: 4200 },
    { m: "May", gasto: 4010, ingreso: 4650 },
    { m: "Jun", gasto: 2640, ingreso: 4200 },
  ];

  // gasto por categoría este mes (para donut / barras)
  const byCat = [
    { cat: "hogar",      v: 1650000 },
    { cat: "mercado",    v: 612300 },
    { cat: "restaurant", v: 388000 },
    { cat: "servicios",  v: 328300 },
    { cat: "ocio",       v: 224900 },
    { cat: "transporte", v: 161200 },
    { cat: "salud",      v: 64200 },
  ];

  // inversiones
  const investments = [
    { id: "i1", name: "AAPL",            type: "stock",  icon: "🍎", platform: "Robinhood",     basis: 3100000, value: 3780000, src: "auto", flows: 6 },
    { id: "i2", name: "Bitcoin",         type: "crypto", icon: "₿",  platform: "Binance",       basis: 2400000, value: 2822000, src: "auto", flows: 4 },
    { id: "i3", name: "CDT Bancolombia", type: "fixed",  icon: "🏦", platform: "12m · 8% E.A.", basis: 5000000, value: 5125000, src: "calc", flows: 1 },
    { id: "i4", name: "Panadería",       type: "biz",    icon: "🥐", platform: "50% propiedad", basis: 12000000, value: 14500000, src: "manual", flows: 9 },
  ];

  // serie de patrimonio invertido: aportes vs valor
  const invSeries = [
    { m: "Dic", aportes: 14.0, valor: 14.0 },
    { m: "Ene", aportes: 16.5, valor: 16.9 },
    { m: "Feb", aportes: 18.5, valor: 19.4 },
    { m: "Mar", aportes: 20.0, valor: 21.2 },
    { m: "Abr", aportes: 22.5, valor: 24.1 },
    { m: "May", aportes: 22.5, valor: 25.6 },
    { m: "Jun", aportes: 22.5, valor: 26.2 },
  ];

  const fmt = (n, opts = {}) => {
    const sign = n < 0 ? "-" : "";
    const abs = Math.abs(n);
    return sign + "$" + abs.toLocaleString("es-CO", opts);
  };
  const fmtK = (n) => "$" + (n / 1000000).toLocaleString("es-CO", { maximumFractionDigits: 1 }) + "M";

  window.DATA = { cats, members, people, projects, accounts, tx, budgets, trend, byCat, investments, invSeries, fmt, fmtK };
})();
