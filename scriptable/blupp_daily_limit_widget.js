// =============================================================================
// BLUPP - Daily Spending Limit Square iOS Widget (Scriptable)
// =============================================================================
// Automatically syncs with your Blupp Supabase database and matches Blupp's
// warm obsidian + terracotta aesthetic.
// =============================================================================

// --- CONFIGURATION ---
const CONFIG = {
  supabaseUrl: "https://dmlcckzwofoaubzcszxl.supabase.co",
  supabaseKey: "sb_publishable_EqTLQz8elz3Syp3-k4OAgQ_MSnDGjJZ",
  userId:
    args.widgetParameter && args.widgetParameter.trim()
      ? args.widgetParameter.trim()
      : typeof globalThis !== "undefined" && globalThis.BLUPP_USER_ID
      ? globalThis.BLUPP_USER_ID
      : "fb91c97c-675b-4f8d-882b-d31d11ef2126",

  currency: "RM",
  appUrl: "https://bluppblupp.vercel.app",
  fixedDailyLimit: null,
  fallbackMonthlyBudget: 700,
};

// --- TRANSFER / TOP-UP FILTER (matches Blupp FinanceState.isTransferOrTopUp) ---
function isTransferOrTopUp(t) {
  const cat = (t.category_id || "").toLowerCase();
  if (
    cat === "bank_transfer" ||
    cat === "investment_deposit" ||
    cat === "investment" ||
    cat === "savings"
  ) {
    return true;
  }

  const combined = `${t.title || ""} ${t.note || ""}`.toLowerCase();

  // Investment / Savings deposits & funding
  const investKeywords = [
    "investment",
    "asnb",
    "tabung haji",
    "versa",
    "stashaway",
    "initial deposit",
    "deposit into",
    "funding for",
    "invest",
  ];
  if (investKeywords.some((k) => combined.includes(k))) {
    return true;
  }

  // Bank Islam and inter-bank topups / transfers
  const isTransferWord =
    combined.includes("transfer") ||
    combined.includes("topup") ||
    combined.includes("top-up") ||
    combined.includes("top up");

  if (combined.includes("bank islam") && isTransferWord) {
    return true;
  }

  const bankTargets = [
    "from bank",
    "to bank",
    "bank to bank",
    "interbank",
    "inter-bank",
    "cimb",
    "maybank",
    "islam",
    "another bank",
    "internal",
  ];
  if (isTransferWord && bankTargets.some((k) => combined.includes(k))) {
    return true;
  }

  return false;
}

// --- DATA FETCHING ---
async function supabaseGet(path) {
  const req = new Request(`${CONFIG.supabaseUrl}/rest/v1/${path}`);
  req.headers = {
    apikey: CONFIG.supabaseKey,
    Authorization: `Bearer ${CONFIG.supabaseKey}`,
    Accept: "application/json",
    "Cache-Control": "no-cache, no-store, must-revalidate",
    Pragma: "no-cache",
  };
  req.timeoutInterval = 12;
  return await req.loadJSON();
}

async function fetchSpendingData() {
  const now = new Date();
  const year = now.getFullYear();
  const month = now.getMonth();
  const day = now.getDate();

  const daysInMonth = new Date(year, month + 1, 0).getDate();
  const remainingDays = Math.max(1, daysInMonth - day);

  // Match Blupp's Dart DateTime.parse (which reads the ISO string's UTC date fields
  // without shifting +00:00 timestamps into local UTC+8)
  const pad2 = (n) => String(n).padStart(2, "0");
  const queryStart = `${year}-${pad2(month + 1)}-01T00:00:00Z`;
  const queryEnd = `${year}-${pad2(month + 1)}-${pad2(daysInMonth)}T23:59:59.999Z`;

  try {
    // 1. Fetch monthly budget from profiles
    let monthlyBudget = CONFIG.fallbackMonthlyBudget;
    const profiles = await supabaseGet(
      `profiles?id=eq.${encodeURIComponent(CONFIG.userId)}&select=monthly_budget`
    );
    if (
      Array.isArray(profiles) &&
      profiles.length > 0 &&
      profiles[0].monthly_budget != null
    ) {
      monthlyBudget = Number(profiles[0].monthly_budget);
    }

    // 2. Fetch expense transactions around this month (including title, note, category_id)
    const txns = await supabaseGet(
      `transactions?user_id=eq.${encodeURIComponent(CONFIG.userId)}` +
        `&type=eq.expense` +
        `&date=gte.${encodeURIComponent(queryStart)}` +
        `&date=lte.${encodeURIComponent(queryEnd)}` +
        `&select=amount,date,title,note,category_id`
    );

    let spentToday = 0;
    let spentBeforeToday = 0;

    if (Array.isArray(txns)) {
      for (const t of txns) {
        if (isTransferOrTopUp(t)) continue;

        const d = new Date(t.date);
        if (d.getUTCFullYear() !== year || d.getUTCMonth() !== month) continue;

        const amt = Number(t.amount) || 0;
        const txDay = d.getUTCDate();
        if (txDay === day) {
          spentToday += amt;
        } else if (txDay < day) {
          spentBeforeToday += amt;
        }
      }
    }

    // 3. Calculate daily allowance (exact match with Blupp AnalyticsScreen)
    const totalSpentMonth = spentBeforeToday + spentToday;
    const spendingBalanceLeft = Math.max(0, monthlyBudget - totalSpentMonth);
    const pctUsed =
      monthlyBudget > 0
        ? Math.min(100, Math.round((totalSpentMonth / monthlyBudget) * 100))
        : 0;

    const todayStartLimit =
      Math.max(0, monthlyBudget - spentBeforeToday) / remainingDays;

    const dailyLimit =
      CONFIG.fixedDailyLimit !== null && CONFIG.fixedDailyLimit > 0
        ? CONFIG.fixedDailyLimit
        : spendingBalanceLeft / remainingDays;

    return {
      spentToday,
      dailyLimit,
      todayStartLimit:
        CONFIG.fixedDailyLimit !== null && CONFIG.fixedDailyLimit > 0
          ? CONFIG.fixedDailyLimit
          : todayStartLimit,
      monthlyBudget,
      totalSpentMonth,
      spendingBalanceLeft,
      remainingDays,
      pctUsed,
      offline: false,
    };
  } catch (err) {
    console.error(err);
    const fallbackLimit =
      CONFIG.fixedDailyLimit !== null
        ? CONFIG.fixedDailyLimit
        : CONFIG.fallbackMonthlyBudget / remainingDays;
    return {
      spentToday: 0,
      dailyLimit: fallbackLimit,
      todayStartLimit: fallbackLimit,
      monthlyBudget: CONFIG.fallbackMonthlyBudget,
      totalSpentMonth: 0,
      spendingBalanceLeft: CONFIG.fallbackMonthlyBudget,
      remainingDays,
      pctUsed: 0,
      offline: true,
    };
  }
}

// --- HELPERS ---
function formatMoney(val) {
  return `${CONFIG.currency} ${Math.abs(val).toFixed(2)}`;
}

function getStatus(data) {
  const overBudget = data.spendingBalanceLeft <= 0 && data.monthlyBudget > 0;
  const overToday =
    data.todayStartLimit > 0
      ? data.spentToday > data.todayStartLimit
      : data.spentToday > 0;

  if (overBudget || overToday) {
    return {
      shortMessage: "Out of limit!",
      message: "You're out of your limit!",
      symbol: "xmark.octagon.fill",
      accent: new Color("#FF6B6B"),
      barColor: new Color("#FF6B6B"),
      badgeBg: new Color("#FF6B6B", 0.16),
      isOver: true,
    };
  }

  const todayRatio =
    data.todayStartLimit > 0 ? data.spentToday / data.todayStartLimit : 0;

  if (todayRatio >= 0.8) {
    return {
      shortMessage: "Almost at limit",
      message: "You're doing good — tight today",
      symbol: "exclamationmark.triangle.fill",
      accent: new Color("#F29B56"),
      barColor: new Color("#E68B50"),
      badgeBg: new Color("#E68B50", 0.16),
      isOver: false,
    };
  }

  return {
    shortMessage: "You're doing good",
    message: "You're doing good!",
    symbol: "checkmark.circle.fill",
    accent: new Color("#4ADE80"),
    barColor: new Color("#E68B50"), // Blupp signature warm peach-orange bar
    badgeBg: new Color("#4ADE80", 0.14),
    isOver: false,
  };
}

function drawProgressBar(progress, width, height, fillColor) {
  const ctx = new DrawContext();
  ctx.size = new Size(width, height);
  ctx.opaque = false;
  ctx.respectScreenScale = true;

  // Warm dark track (matches Blupp Monthly Budget vs Expenses bar)
  const trackPath = new Path();
  trackPath.addRoundedRect(new Rect(0, 0, width, height), height / 2, height / 2);
  ctx.addPath(trackPath);
  ctx.setFillColor(new Color("#2E231D"));
  ctx.fillPath();

  // Fill bar
  const clamped = Math.max(0, Math.min(1, progress));
  const fillWidth = Math.max(clamped > 0 ? height : 0, width * clamped);
  if (fillWidth > 0) {
    const fillPath = new Path();
    fillPath.addRoundedRect(
      new Rect(0, 0, fillWidth, height),
      height / 2,
      height / 2
    );
    ctx.addPath(fillPath);
    ctx.setFillColor(fillColor);
    ctx.fillPath();
  }

  return ctx.getImage();
}

// --- WIDGET UI (Blupp Warm Obsidian + Terracotta Aesthetic) ---
function createWidget(data) {
  const widget = new ListWidget();
  const isSmall =
    config.widgetFamily !== "medium" && config.widgetFamily !== "large";

  // Warm deep espresso-obsidian gradient matching Blupp dark theme
  const gradient = new LinearGradient();
  gradient.locations = [0, 0.55, 1];
  gradient.colors = [
    new Color("#1C1511"),
    new Color("#130E0B"),
    new Color("#0E0A08"),
  ];
  gradient.startPoint = new Point(0, 0);
  gradient.endPoint = new Point(1, 1);
  widget.backgroundGradient = gradient;
  widget.setPadding(14, 14, 13, 14);

  const status = getStatus(data);
  const progress =
    data.monthlyBudget > 0 ? data.totalSpentMonth / data.monthlyBudget : 0;

  // 1. Top Header Row: "DAILY LIMIT" + Blupp-style "21d left" pill
  const header = widget.addStack();
  header.layoutHorizontally();
  header.centerAlignContent();

  const title = header.addText("DAILY LIMIT");
  title.font = Font.boldSystemFont(9.5);
  title.textColor = new Color("#A6978C");

  header.addSpacer();

  const daysPill = header.addStack();
  daysPill.backgroundColor = new Color("#2A1F18");
  daysPill.cornerRadius = 8;
  daysPill.setPadding(2.5, 6.5, 2.5, 6.5);
  const daysTxt = daysPill.addText(
    data.offline ? "Offline" : `${data.remainingDays}d left`
  );
  daysTxt.font = Font.semiboldSystemFont(9);
  daysTxt.textColor = new Color("#E68B50");

  widget.addSpacer(8);

  // 2. Hero Daily Allowance (warm Blupp serif-inspired / bold white)
  const amountRow = widget.addStack();
  amountRow.layoutHorizontally();
  amountRow.bottomAlignContent();

  const mainLabel = amountRow.addText(formatMoney(data.dailyLimit));
  mainLabel.font = new Font("Georgia-Bold", isSmall ? 24 : 28);
  mainLabel.textColor = status.isOver ? status.accent : new Color("#FAF6F2");
  mainLabel.minimumScaleFactor = 0.65;
  mainLabel.lineLimit = 1;

  const perDay = amountRow.addText(" /day");
  perDay.font = Font.mediumSystemFont(isSmall ? 11 : 13);
  perDay.textColor = new Color("#9A8B80");

  widget.addSpacer(3);

  // 3. Subtitle: Remaining balance + % used (mirrors Analytics screen)
  const subLabel = widget.addText(
    `${formatMoney(data.spendingBalanceLeft)} left · ${data.pctUsed}%`
  );
  subLabel.font = Font.mediumSystemFont(isSmall ? 10.5 : 12);
  subLabel.textColor = new Color("#9A8B80");
  subLabel.lineLimit = 1;
  subLabel.minimumScaleFactor = 0.8;

  widget.addSpacer(10);

  // 4. Blupp Warm Terracotta Progress Bar
  const barWidth = isSmall ? 128 : 280;
  const barImg = drawProgressBar(progress, barWidth, 6.5, status.barColor);
  const barNode = widget.addImage(barImg);
  barNode.imageSize = new Size(barWidth, 6.5);

  widget.addSpacer(10);

  // 5. Native SF Symbol Status Pill
  const badge = widget.addStack();
  badge.layoutHorizontally();
  badge.centerAlignContent();
  badge.backgroundColor = status.badgeBg;
  badge.cornerRadius = 9;
  badge.setPadding(5, 8, 5, 8);

  const sym = SFSymbol.named(status.symbol);
  sym.applyFont(Font.semiboldSystemFont(11));
  const iconImg = badge.addImage(sym.image);
  iconImg.tintColor = status.accent;
  iconImg.imageSize = new Size(12, 12);

  badge.addSpacer(5);

  const statusText = badge.addText(
    isSmall ? status.shortMessage : status.message
  );
  statusText.font = Font.semiboldSystemFont(isSmall ? 10.5 : 12);
  statusText.textColor = status.accent;
  statusText.lineLimit = 1;
  statusText.minimumScaleFactor = 0.75;

  if (!isSmall) {
    badge.addSpacer();
    const spentTxt = badge.addText(`Today ${formatMoney(data.spentToday)}`);
    spentTxt.font = Font.mediumSystemFont(11);
    spentTxt.textColor = new Color("#D6C9BF");
  }

  // Tap widget to open Blupp web app directly
  widget.url = CONFIG.appUrl;

  // Request the fastest refresh interval iOS allows (5 min; iOS schedules actual reloads)
  widget.refreshAfterDate = new Date(Date.now() + 5 * 60 * 1000);

  return widget;
}

// --- RUN ---
const data = await fetchSpendingData();
const widget = createWidget(data);

if (config.runsInWidget || config.runsWithSiri) {
  Script.setWidget(widget);
} else {
  // Always push fresh data to the Home Screen widget even when run manually or via Shortcuts
  Script.setWidget(widget);
  if (!args.shortcutParameter) {
    await widget.presentSmall();
  }
}

Script.complete();
