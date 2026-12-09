// =============================================================================
// BLUPP - Daily Spending Limit iOS Widget (Scriptable)
// =============================================================================
// How to use:
// 1. Install the "Scriptable" app from the iOS App Store.
// 2. Create a new script in Scriptable and paste this entire file.
// 3. Long-press your iPhone Home Screen -> "+" -> Search "Scriptable" ->
//    Add a Small or Medium widget -> Tap the widget -> Choose this script.
// =============================================================================

// --- CONFIGURATION ---
const CONFIG = {
  // Supabase connection (pre-filled from your Blupp app)
  supabaseUrl: "https://dmlcckzwofoaubzcszxl.supabase.co",
  supabaseKey: "sb_publishable_EqTLQz8elz3Syp3-k4OAgQ_MSnDGjJZ",
  userId: (args.widgetParameter && args.widgetParameter.trim())
    ? args.widgetParameter.trim()
    : (typeof globalThis !== "undefined" && globalThis.BLUPP_USER_ID)
      ? globalThis.BLUPP_USER_ID
      : "fb91c97c-675b-4f8d-882b-d31d11ef2126",

  // Currency symbol
  currency: "RM",

  // Set a fixed daily limit (e.g. 50) to override the auto-calculated budget.
  // Leave as null to automatically calculate from your Blupp monthly_budget.
  fixedDailyLimit: null,

  // Fallback monthly budget if offline
  fallbackMonthlyBudget: 3200,
};

// --- DATA FETCHING ---
async function supabaseGet(path) {
  const req = new Request(`${CONFIG.supabaseUrl}/rest/v1/${path}`);
  req.headers = {
    apikey: CONFIG.supabaseKey,
    Authorization: `Bearer ${CONFIG.supabaseKey}`,
    Accept: "application/json",
  };
  req.timeoutInterval = 10;
  return await req.loadJSON();
}

async function fetchSpendingData() {
  const now = new Date();
  const year = now.getFullYear();
  const month = now.getMonth();
  const day = now.getDate();

  const startOfMonth = new Date(year, month, 1, 0, 0, 0).toISOString();
  const startOfToday = new Date(year, month, day, 0, 0, 0).toISOString();
  const endOfToday = new Date(year, month, day, 23, 59, 59, 999).toISOString();

  const daysInMonth = new Date(year, month + 1, 0).getDate();
  const remainingDays = Math.max(1, daysInMonth - day);

  try {
    // 1. Fetch monthly budget from profiles
    let monthlyBudget = CONFIG.fallbackMonthlyBudget;
    const profiles = await supabaseGet(
      `profiles?id=eq.${encodeURIComponent(CONFIG.userId)}&select=monthly_budget`
    );
    if (Array.isArray(profiles) && profiles.length > 0 && profiles[0].monthly_budget != null) {
      monthlyBudget = Number(profiles[0].monthly_budget);
    }

    // 2. Fetch all expense transactions for this month
    const txns = await supabaseGet(
      `transactions?user_id=eq.${encodeURIComponent(CONFIG.userId)}` +
        `&type=eq.expense` +
        `&date=gte.${encodeURIComponent(startOfMonth)}` +
        `&date=lte.${encodeURIComponent(endOfToday)}` +
        `&select=amount,date`
    );

    let spentToday = 0;
    let spentBeforeToday = 0;

    if (Array.isArray(txns)) {
      const todayStartMs = new Date(startOfToday).getTime();
      for (const t of txns) {
        const amt = Number(t.amount) || 0;
        const tMs = new Date(t.date).getTime();
        if (tMs >= todayStartMs) {
          spentToday += amt;
        } else {
          spentBeforeToday += amt;
        }
      }
    }

    // 3. Calculate daily limit (matches Blupp Analytics: spendingBalanceLeft / remainingDays)
    const totalSpentMonth = spentBeforeToday + spentToday;
    const spendingBalanceLeft = Math.max(0, monthlyBudget - totalSpentMonth);
    const todayStartLimit = Math.max(0, monthlyBudget - spentBeforeToday) / remainingDays;

    let dailyLimit;
    if (CONFIG.fixedDailyLimit !== null && CONFIG.fixedDailyLimit > 0) {
      dailyLimit = CONFIG.fixedDailyLimit;
    } else {
      dailyLimit = spendingBalanceLeft / remainingDays;
    }

    return {
      spentToday,
      dailyLimit,
      todayStartLimit: CONFIG.fixedDailyLimit !== null && CONFIG.fixedDailyLimit > 0
        ? CONFIG.fixedDailyLimit
        : todayStartLimit,
      monthlyBudget,
      totalSpentMonth,
      spendingBalanceLeft,
      remainingDays,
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
      offline: true,
    };
  }
}

// --- HELPERS ---
function formatMoney(val) {
  return `${CONFIG.currency} ${Math.abs(val).toFixed(2)}`;
}

function getStatus(spent, limit) {
  if (limit <= 0 && spent > 0) {
    return {
      message: "You're out of your limit!",
      shortMessage: "Out of limit!",
      emoji: "🚨",
      accent: new Color("#FF5C77"),
      badgeBg: new Color("#FF5C77", 0.2),
      isOver: true,
    };
  }

  const ratio = limit > 0 ? spent / limit : 0;

  if (spent > limit) {
    return {
      message: "You're out of your limit!",
      shortMessage: "Out of limit!",
      emoji: "🚨",
      accent: new Color("#FF5C77"),
      badgeBg: new Color("#FF5C77", 0.2),
      isOver: true,
    };
  } else if (ratio >= 0.8) {
    return {
      message: "You're doing good — almost at limit",
      shortMessage: "Almost at limit",
      emoji: "⚡",
      accent: new Color("#FFB800"),
      badgeBg: new Color("#FFB800", 0.2),
      isOver: false,
    };
  } else {
    return {
      message: "You're doing good!",
      shortMessage: "You're doing good!",
      emoji: "✨",
      accent: new Color("#00D68F"),
      badgeBg: new Color("#00D68F", 0.2),
      isOver: false,
    };
  }
}

function drawProgressBar(progress, width, height, fillColor) {
  const ctx = new DrawContext();
  ctx.size = new Size(width, height);
  ctx.opaque = false;
  ctx.respectScreenScale = true;

  // Track background
  const trackPath = new Path();
  trackPath.addRoundedRect(new Rect(0, 0, width, height), height / 2, height / 2);
  ctx.addPath(trackPath);
  ctx.setFillColor(new Color("#FFFFFF", 0.14));
  ctx.fillPath();

  // Fill bar
  const clamped = Math.max(0, Math.min(1, progress));
  const fillWidth = Math.max(clamped > 0 ? height : 0, width * clamped);
  if (fillWidth > 0) {
    const fillPath = new Path();
    fillPath.addRoundedRect(new Rect(0, 0, fillWidth, height), height / 2, height / 2);
    ctx.addPath(fillPath);
    ctx.setFillColor(fillColor);
    ctx.fillPath();
  }

  return ctx.getImage();
}

// --- WIDGET UI (Square / Small Widget) ---
function createWidget(data) {
  const widget = new ListWidget();
  const isSmall = config.widgetFamily !== "medium" && config.widgetFamily !== "large";

  // Dark gradient background
  const gradient = new LinearGradient();
  gradient.locations = [0, 1];
  gradient.colors = [new Color("#14151F"), new Color("#1E1F2E")];
  widget.backgroundGradient = gradient;
  widget.setPadding(14, 14, 14, 14);

  const status = getStatus(data.spentToday, data.todayStartLimit);
  const progress = data.monthlyBudget > 0 ? data.totalSpentMonth / data.monthlyBudget : 1;

  // Header row
  const header = widget.addStack();
  header.layoutHorizontally();
  header.centerAlignContent();

  const title = header.addText("DAILY LIMIT");
  title.font = Font.boldSystemFont(10);
  title.textColor = new Color("#A0A3BD");

  header.addSpacer();

  if (data.offline) {
    const offTxt = header.addText("Offline");
    offTxt.font = Font.mediumSystemFont(10);
    offTxt.textColor = new Color("#FFB800");
  } else {
    const dateFmt = new DateFormatter();
    dateFmt.dateFormat = "d MMM";
    const dateTxt = header.addText(dateFmt.string(new Date()));
    dateTxt.font = Font.mediumSystemFont(10);
    dateTxt.textColor = new Color("#6E7191");
  }

  widget.addSpacer(8);

  // Main amount (Safe daily allowance, matching Blupp Analytics)
  const mainLabel = widget.addText(`${formatMoney(data.dailyLimit)}`);
  mainLabel.font = Font.boldSystemFont(isSmall ? 24 : 28);
  mainLabel.textColor = status.isOver ? status.accent : Color.white();
  mainLabel.minimumScaleFactor = 0.7;
  mainLabel.lineLimit = 1;

  const subLabel = widget.addText(
    isSmall
      ? `/ day · ${data.remainingDays}d left`
      : `/ day · ${formatMoney(data.spendingBalanceLeft)} left (${data.remainingDays} days)`
  );
  subLabel.font = Font.mediumSystemFont(isSmall ? 11 : 12);
  subLabel.textColor = new Color("#A0A3BD");
  subLabel.lineLimit = 1;

  widget.addSpacer(8);

  // Progress bar
  const barWidth = isSmall ? 128 : 280;
  const barImg = drawProgressBar(progress, barWidth, 7, status.accent);
  const barNode = widget.addImage(barImg);
  barNode.imageSize = new Size(barWidth, 7);

  widget.addSpacer(8);

  // Status badge pill
  const badge = widget.addStack();
  badge.layoutHorizontally();
  badge.centerAlignContent();
  badge.backgroundColor = status.badgeBg;
  badge.cornerRadius = 8;
  badge.setPadding(5, 7, 5, 7);

  const statusText = badge.addText(
    `${status.emoji} ${isSmall ? status.shortMessage : status.message}`
  );
  statusText.font = Font.semiboldSystemFont(isSmall ? 10.5 : 12);
  statusText.textColor = status.accent;
  statusText.lineLimit = 1;
  statusText.minimumScaleFactor = 0.75;

  if (!isSmall) {
    badge.addSpacer();
    const spentTxt = badge.addText(`Spent ${formatMoney(data.spentToday)}`);
    spentTxt.font = Font.mediumSystemFont(11);
    spentTxt.textColor = new Color("#D9DBE9");
  }

  // Refresh every 15 minutes
  widget.refreshAfterDate = new Date(Date.now() + 15 * 60 * 1000);

  return widget;
}

// --- RUN ---
const data = await fetchSpendingData();
const widget = createWidget(data);

if (config.runsInWidget) {
  Script.setWidget(widget);
} else {
  // Preview as square (Small) widget in Scriptable app
  await widget.presentSmall();
}

Script.complete();
