import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../models/finance_state.dart';
import '../theme/app_theme.dart';
import '../widgets/blupp_ui.dart';
import '../widgets/category_budget_sheet.dart';
import 'fomo_screen.dart';

class AnalyticsScreen extends StatefulWidget {
  final FinanceState state;

  const AnalyticsScreen({super.key, required this.state});

  @override
  State<AnalyticsScreen> createState() => _AnalyticsScreenState();
}

class _AnalyticsScreenState extends State<AnalyticsScreen>
    with SingleTickerProviderStateMixin {
  late AnimationController _chartAnimController;
  late Animation<double> _chartProgressAnim;
  int _selectedFilter = 0; // 0: All, 1: Income, 2: Outcome, 3: Budget

  @override
  void initState() {
    super.initState();
    _chartAnimController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 900),
    );
    _chartProgressAnim = CurvedAnimation(
      parent: _chartAnimController,
      curve: Curves.easeOutCubic,
    );
    _chartAnimController.forward();
  }

  @override
  void dispose() {
    _chartAnimController.dispose();
    super.dispose();
  }

  List<_MonthlyFlowPoint> _buildSixMonthFlow() {
    const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    final now = DateTime.now();
    final points = <_MonthlyFlowPoint>[];
    for (int offset = 5; offset >= 0; offset--) {
      final date = DateTime(now.year, now.month - offset, 1);
      double income = 0;
      double outcome = 0;
      for (final tx in widget.state.transactions) {
        if (widget.state.isTransferOrTopUp(tx)) continue;
        if (tx.date.year == date.year && tx.date.month == date.month) {
          if (tx.type == TransactionType.income) {
            income += tx.amount;
          } else {
            outcome += tx.amount;
          }
        }
      }
      points.add(_MonthlyFlowPoint(
        label: months[date.month - 1],
        income: income,
        outcome: outcome,
        isCurrent: offset == 0,
      ));
    }
    return points;
  }

  @override
  Widget build(BuildContext context) {
    final breakdown = widget.state.categoryExpenseBreakdown;
    final totalExpense = widget.state.totalExpensesThisMonth;
    final totalIncome = widget.state.totalIncomeThisMonth;
    final spendingBalanceLeft = widget.state.spendingBalanceLeft;
    final budget = widget.state.monthlySpendingBudget;
    final flowPoints = _buildSixMonthFlow();

    final now = DateTime.now();
    final daysInMonth = DateTime(now.year, now.month + 1, 0).day;
    final remainingDays = (daysInMonth - now.day).clamp(1, 31);
    final dailyAllowance = spendingBalanceLeft / remainingDays;

    return Scaffold(
      backgroundColor: AppTheme.background,
      appBar: AppBar(
        backgroundColor: AppTheme.background,
        elevation: 0,
        surfaceTintColor: Colors.transparent,
        title: Text(
          "Analytics",
          style: TextStyle(
            color: AppTheme.textPrimary,
            fontSize: 26,
            fontWeight: FontWeight.w700,
            letterSpacing: -0.9,
          ),
        ),
        actions: [
          Padding(
            padding: const EdgeInsets.only(right: 12),
            child: IconButton(
              onPressed: () => CategoryBudgetSheet.show(context, state: widget.state),
              icon: Icon(Icons.tune_rounded, color: AppTheme.textSecondary, size: 20),
              tooltip: 'Category Budgets',
            ),
          ),
        ],
      ),
      body: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(20, 8, 20, 32),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            BluppSegmentedTabs(
              labels: const ['All', 'Income', 'Outcome', 'Savings'],
              selectedIndex: _selectedFilter,
              onChanged: (i) {
                setState(() => _selectedFilter = i);
                _chartAnimController.forward(from: 0);
              },
            ),
            const SizedBox(height: 20),

            _buildHeroBalanceAndWave(
              balanceLeft: spendingBalanceLeft,
              totalIncome: totalIncome,
              totalExpense: totalExpense,
              budget: budget,
              remainingDays: remainingDays,
              flowPoints: flowPoints,
            ),
            const SizedBox(height: 18),

            _buildLavenderInsightBanner(context, dailyAllowance, remainingDays, budget, totalExpense),
            const SizedBox(height: 16),

            _buildBudgetVsExpensesCard(context, budget, totalExpense),
            const SizedBox(height: 16),

            _buildSpendingCheckCard(context),
            const SizedBox(height: 24),

            _buildCategoryBreakdownSection(breakdown, totalExpense),
            const SizedBox(height: 30),
          ],
        ),
      ),
    );
  }

  Widget _buildHeroBalanceAndWave({
    required double balanceLeft,
    required double totalIncome,
    required double totalExpense,
    required double budget,
    required int remainingDays,
    required List<_MonthlyFlowPoint> flowPoints,
  }) {
    final String heroLabel;
    final double heroAmount;
    switch (_selectedFilter) {
      case 1:
        heroLabel = 'TOTAL INCOME THIS MONTH';
        heroAmount = totalIncome;
        break;
      case 2:
        heroLabel = 'TOTAL SPENT THIS MONTH';
        heroAmount = totalExpense;
        break;
      case 3:
        heroLabel = 'MONTHLY SPENDING TARGET';
        heroAmount = budget;
        break;
      default:
        heroLabel = 'TOTAL SPENDING BALANCE LEFT';
        heroAmount = balanceLeft;
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Expanded(
              child: Text(
                heroLabel,
                style: TextStyle(
                  color: AppTheme.textSecondary,
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                  letterSpacing: 0.6,
                ),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            BluppPill(
              label: "$remainingDays days left",
              color: AppTheme.accentInk,
            ),
          ],
        ),
        const SizedBox(height: 8),
        BluppAmountText(
          formatted: AppTheme.formatCurrency(heroAmount),
          size: 36,
        ),
        const SizedBox(height: 18),
        Container(
          padding: const EdgeInsets.fromLTRB(12, 20, 12, 14),
          decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
          child: Column(
            children: [
              SizedBox(
                height: 136,
                width: double.infinity,
                child: AnimatedBuilder(
                  animation: _chartProgressAnim,
                  builder: (context, _) {
                    return CustomPaint(
                      painter: _WaveCashflowPainter(
                        points: flowPoints,
                        progress: _chartProgressAnim.value,
                        showIncome: _selectedFilter == 0 || _selectedFilter == 1 || _selectedFilter == 3,
                        showOutcome: _selectedFilter == 0 || _selectedFilter == 2 || _selectedFilter == 3,
                        highlightLabel: AppTheme.formatCurrency(
                          _selectedFilter == 2 ? totalExpense : totalIncome,
                        ),
                      ),
                    );
                  },
                ),
              ),
              const SizedBox(height: 10),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: flowPoints.map((p) {
                  return Text(
                    p.label,
                    style: TextStyle(
                      color: p.isCurrent ? AppTheme.accentInk : AppTheme.textMuted,
                      fontSize: 11.5,
                      fontWeight: p.isCurrent ? FontWeight.w700 : FontWeight.w500,
                    ),
                  );
                }).toList(),
              ),
            ],
          ),
        ),
      ],
    );
  }

  // ignore: unused_element
  Widget _buildIncomeOutcomeGrid(double totalIncome, double totalExpense) {
    return Row(
      children: [
        Expanded(
          child: Container(
            padding: const EdgeInsets.all(16),
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(
                  width: 38,
                  height: 38,
                  decoration: const BoxDecoration(
                    color: AppTheme.accentLime,
                    shape: BoxShape.circle,
                  ),
                  child: const Icon(Icons.south_west_rounded, size: 18, color: Color(0xFF0B0B0D)),
                ),
                const SizedBox(height: 14),
                BluppAmountText(
                  formatted: AppTheme.formatCurrency(totalIncome),
                  size: 20,
                  weight: FontWeight.w700,
                  letterSpacing: -0.5,
                ),
                const SizedBox(height: 3),
                Text(
                  'Total Income',
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 12, fontWeight: FontWeight.w500),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(width: 12),
        Expanded(
          child: Container(
            padding: const EdgeInsets.all(16),
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(
                  width: 38,
                  height: 38,
                  decoration: const BoxDecoration(
                    color: AppTheme.accentLavender,
                    shape: BoxShape.circle,
                  ),
                  child: const Icon(Icons.north_east_rounded, size: 18, color: Color(0xFF0B0B0D)),
                ),
                const SizedBox(height: 14),
                BluppAmountText(
                  formatted: AppTheme.formatCurrency(totalExpense),
                  size: 20,
                  weight: FontWeight.w700,
                  letterSpacing: -0.5,
                ),
                const SizedBox(height: 3),
                Text(
                  'Total Outcome',
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 12, fontWeight: FontWeight.w500),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildLavenderInsightBanner(
    BuildContext context,
    double dailyAllowance,
    int remainingDays,
    double budget,
    double totalExpense,
  ) {
    final pctUsed = budget > 0 ? ((totalExpense / budget) * 100).clamp(0.0, 999.0) : 0.0;
    final onTrack = dailyAllowance > 40;
    return InkWell(
      onTap: () => CategoryBudgetSheet.show(context, state: widget.state),
      borderRadius: BorderRadius.circular(AppTheme.radiusLg),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 16),
        decoration: BoxDecoration(
          gradient: const LinearGradient(
            begin: Alignment.topLeft,
            end: Alignment.bottomRight,
            colors: [Color(0xFFC46B5C), Color(0xFFE88B42)],
          ),
          borderRadius: BorderRadius.circular(AppTheme.radiusLg),
          boxShadow: [
            BoxShadow(
              color: const Color(0xFFE88B42).withValues(alpha: 0.28),
              blurRadius: 18,
              offset: const Offset(0, 6),
            ),
          ],
        ),
        child: Row(
          children: [
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    "${AppTheme.formatCurrency(dailyAllowance)} / day",
                    style: AppTheme.numeric(
                      size: 18,
                      weight: FontWeight.w800,
                      color: Colors.white,
                      letterSpacing: -0.4,
                    ),
                  ),
                  const SizedBox(height: 3),
                  Text(
                    "Safe daily allowance · ${pctUsed.toStringAsFixed(0)}% of budget used (${onTrack ? 'On track' : 'Tight budget'})",
                    style: const TextStyle(
                      color: Colors.white70,
                      fontSize: 12,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(width: 8),
            const Icon(Icons.chevron_right_rounded, color: Colors.white, size: 22),
          ],
        ),
      ),
    );
  }

  Widget _buildBudgetVsExpensesCard(
    BuildContext context,
    double budget,
    double totalExpense,
  ) {
    final ratio = budget > 0 ? (totalExpense / budget).clamp(0.0, 1.0) : 0.0;
    final pct = budget > 0 ? (totalExpense / budget * 100) : 0.0;
    final isOver = budget > 0 && totalExpense > budget;
    final diff = (budget - totalExpense).abs();
    final barColor = isOver ? AppTheme.expenseCoral : AppTheme.accentLime;

    return InkWell(
      onTap: () => CategoryBudgetSheet.show(context, state: widget.state),
      borderRadius: BorderRadius.circular(AppTheme.radiusLg),
      child: Container(
        padding: const EdgeInsets.all(18),
        decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  "Monthly Budget vs Expenses",
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 14.5,
                    fontWeight: FontWeight.w700,
                    letterSpacing: -0.2,
                  ),
                ),
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                  decoration: BoxDecoration(
                    color: barColor.withValues(alpha: 0.16),
                    borderRadius: BorderRadius.circular(999),
                  ),
                  child: Text(
                    budget > 0
                        ? (isOver ? "${pct.toStringAsFixed(0)}% · Over" : "${pct.toStringAsFixed(0)}% used")
                        : "No budget set",
                    style: TextStyle(
                      color: barColor,
                      fontSize: 11,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 14),
            Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text("Expenses", style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5)),
                      const SizedBox(height: 2),
                      Text(
                        AppTheme.formatCurrency(totalExpense),
                        style: AppTheme.serifDisplay(
                          size: 20,
                          color: isOver ? AppTheme.expenseCoral : AppTheme.textPrimary,
                        ),
                      ),
                    ],
                  ),
                ),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: [
                      Text("Monthly Budget", style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5)),
                      const SizedBox(height: 2),
                      Text(
                        AppTheme.formatCurrency(budget),
                        style: AppTheme.serifDisplay(size: 20, color: AppTheme.textSecondary),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 12),
            AnimatedBuilder(
              animation: _chartProgressAnim,
              builder: (context, _) {
                return ClipRRect(
                  borderRadius: BorderRadius.circular(999),
                  child: LinearProgressIndicator(
                    value: ratio * _chartProgressAnim.value,
                    minHeight: 8,
                    backgroundColor: AppTheme.surfaceBorder.withValues(alpha: 0.4),
                    valueColor: AlwaysStoppedAnimation<Color>(barColor),
                  ),
                );
              },
            ),
            const SizedBox(height: 10),
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  budget <= 0
                      ? "Tap to set monthly category budgets"
                      : (isOver
                          ? "Over budget by ${AppTheme.formatCurrency(diff)}"
                          : "${AppTheme.formatCurrency(diff)} remaining this month"),
                  style: TextStyle(
                    color: isOver ? AppTheme.expenseCoral : AppTheme.textSecondary,
                    fontSize: 12,
                    fontWeight: isOver ? FontWeight.w600 : FontWeight.w500,
                  ),
                ),
                Icon(Icons.tune_rounded, size: 15, color: AppTheme.textMuted),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildSpendingCheckCard(BuildContext context) {
    final avoided = widget.state.fomoWishlist.where((w) => w.avoided).length;
    final saved = widget.state.totalFomoSaved;
    return InkWell(
      onTap: () => Navigator.of(context).push(
        MaterialPageRoute(builder: (_) => FomoScreen(state: widget.state)),
      ),
      borderRadius: BorderRadius.circular(AppTheme.radiusLg),
      child: Container(
        padding: const EdgeInsets.all(16),
        decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
        child: Row(
          children: [
            Container(
              width: 42,
              height: 42,
              decoration: BoxDecoration(
                color: AppTheme.accentTint,
                shape: BoxShape.circle,
              ),
              child: Icon(Icons.psychology_alt_rounded, color: AppTheme.accentInk, size: 20),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Check a purchase',
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 14,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    avoided > 0
                        ? 'You avoided ${AppTheme.formatCurrency(saved)} in impulse buys'
                        : 'See how a purchase affects this month',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5),
                  ),
                ],
              ),
            ),
            Icon(Icons.chevron_right_rounded, color: AppTheme.textMuted, size: 20),
          ],
        ),
      ),
    );
  }

  // ignore: unused_element
  Widget _buildSpendingEquation(double budget, double totalExpense, double balanceLeft) {
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: AppTheme.cardDecoration(),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            "Spending Flow Breakdown",
            style: TextStyle(
              color: AppTheme.textPrimary,
              fontSize: 13,
              fontWeight: FontWeight.w500,
            ),
          ),
          const SizedBox(height: 12),
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              _buildEquationItem("Monthly Target", AppTheme.formatCurrency(budget), AppTheme.textSecondary),
              const Icon(Icons.remove, size: 16, color: AppTheme.expenseCoral),
              _buildEquationItem("Expenses Logged", AppTheme.formatCurrency(totalExpense), AppTheme.expenseCoral),
              const Icon(Icons.drag_handle, size: 16, color: AppTheme.primaryTeal),
              _buildEquationItem("Balance Left", AppTheme.formatCurrency(balanceLeft), AppTheme.primaryTeal),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildEquationItem(String label, String value, Color color) {
    return Expanded(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          Text(
            label,
            style: TextStyle(color: AppTheme.textMuted, fontSize: 10, fontWeight: FontWeight.w500),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
          const SizedBox(height: 4),
          Text(
            value,
            style: TextStyle(color: color, fontSize: 11, fontWeight: FontWeight.w500),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ],
      ),
    );
  }

  Widget _buildCategoryBreakdownSection(Map<String, double> breakdown, double totalExpense) {
    final sortedEntries = breakdown.entries.toList()
      ..sort((a, b) => b.value.compareTo(a.value));

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(
              "Category Breakdown",
              style: TextStyle(
                color: AppTheme.textPrimary,
                fontSize: 17,
                fontWeight: FontWeight.w700,
                letterSpacing: -0.4,
              ),
            ),
            Row(
              children: [
                TextButton.icon(
                  onPressed: () => CategoryBudgetSheet.show(context, state: widget.state),
                  icon: const Icon(Icons.tune_rounded, size: 14, color: AppTheme.primaryTeal),
                  label: const Text(
                    "Budgets",
                    style: TextStyle(
                      color: AppTheme.primaryTeal,
                      fontSize: 12,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
                IconButton(
                  icon: Icon(Icons.replay_rounded, size: 18, color: AppTheme.textSecondary),
                  tooltip: "Replay Animation",
                  onPressed: () {
                    _chartAnimController.reset();
                    _chartAnimController.forward();
                  },
                ),
              ],
            ),
          ],
        ),
        const SizedBox(height: 16),

        if (totalExpense <= 0 || sortedEntries.isEmpty)
          Container(
            padding: const EdgeInsets.all(32),
            alignment: Alignment.center,
            decoration: AppTheme.cardDecoration(),
            child: Text(
              "No expenses recorded this month yet.\nLog transactions in the Expense tab to see live breakdown!",
              style: TextStyle(color: AppTheme.textMuted, height: 1.4),
              textAlign: TextAlign.center,
            ),
          )
        else ...[
          Container(
            padding: const EdgeInsets.symmetric(vertical: 24, horizontal: 16),
            decoration: AppTheme.cardDecoration(),
            child: Center(
              child: AnimatedBuilder(
                animation: _chartProgressAnim,
                builder: (context, child) {
                  return SizedBox(
                    width: 200,
                    height: 200,
                    child: Stack(
                      alignment: Alignment.center,
                      children: [
                        CustomPaint(
                          size: const Size(200, 200),
                          painter: DonutChartPainter(
                            entries: sortedEntries,
                            total: totalExpense,
                            categories: widget.state.categories,
                            progress: _chartProgressAnim.value,
                          ),
                        ),
                        Column(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Text(
                              "Total spent",
                              style: TextStyle(
                                color: AppTheme.textMuted,
                                fontSize: 11,
                                fontWeight: FontWeight.w500,
                              ),
                            ),
                            const SizedBox(height: 2),
                            Text(
                              AppTheme.formatCurrency(totalExpense * _chartProgressAnim.value),
                              style: AppTheme.serifDisplay(
                                size: 20,
                                color: AppTheme.textPrimary,
                              ),
                            ),
                            const SizedBox(height: 2),
                            Text(
                              "${sortedEntries.length} categories",
                              style: TextStyle(
                                color: AppTheme.textSecondary,
                                fontSize: 10.5,
                                fontWeight: FontWeight.w500,
                              ),
                            ),
                          ],
                        ),
                      ],
                    ),
                  );
                },
              ),
            ),
          ),
          const SizedBox(height: 20),

          ...sortedEntries.map((entry) {
            final category = widget.state.getCategoryById(entry.key);
            final amount = entry.value;
            final pct = totalExpense > 0 ? (amount / totalExpense) : 0.0;
            final catBudget = widget.state.getCategoryBudget(entry.key);
            final isOverbudget = catBudget > 0 && amount > catBudget;
            final displayRatio = catBudget > 0 ? (amount / catBudget).clamp(0.0, 1.0) : pct;

            return AnimatedBuilder(
              animation: _chartProgressAnim,
              builder: (context, child) {
                final animPct = displayRatio * _chartProgressAnim.value;

                return Container(
                  margin: const EdgeInsets.only(bottom: 12),
                  padding: const EdgeInsets.all(14),
                  decoration: AppTheme.cardDecoration(),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Row(
                        children: [
                          Container(
                            padding: const EdgeInsets.all(10),
                            decoration: BoxDecoration(
                              color: category.color.withValues(alpha: 0.16),
                              borderRadius: BorderRadius.circular(12),
                              border: Border.all(color: category.color.withValues(alpha: 0.20)),
                            ),
                            child: Icon(category.icon, color: category.color, size: 20),
                          ),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  category.name,
                                  style: TextStyle(
                                    color: AppTheme.textPrimary,
                                    fontSize: 14,
                                    fontWeight: FontWeight.w600,
                                  ),
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  catBudget > 0
                                      ? (isOverbudget
                                          ? "Over budget by ${AppTheme.formatCurrency(amount - catBudget)}"
                                          : "Budget: ${AppTheme.formatCurrency(catBudget)} (${AppTheme.formatCurrency(catBudget - amount)} left)")
                                      : "${(pct * 100).toStringAsFixed(1)}% of total expenses",
                                  style: TextStyle(
                                    color: isOverbudget ? AppTheme.expenseCoral : AppTheme.textMuted,
                                    fontSize: 11,
                                    fontWeight: isOverbudget ? FontWeight.w600 : FontWeight.w400,
                                  ),
                                ),
                              ],
                            ),
                          ),
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: [
                              Text(
                                AppTheme.formatCurrency(amount),
                                style: AppTheme.numeric(
                                  size: 15,
                                  weight: FontWeight.w700,
                                  color: isOverbudget ? AppTheme.expenseCoral : AppTheme.textPrimary,
                                ),
                              ),
                              const SizedBox(height: 3),
                              Container(
                                padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2),
                                decoration: BoxDecoration(
                                  color: category.color.withValues(alpha: 0.16),
                                  borderRadius: BorderRadius.circular(999),
                                ),
                                child: Text(
                                  catBudget > 0
                                      ? "${(amount / catBudget * 100).toStringAsFixed(0)}% of budget"
                                      : "${(pct * 100).toStringAsFixed(1)}%",
                                  style: TextStyle(
                                    color: isOverbudget ? AppTheme.expenseCoral : category.color,
                                    fontSize: 10.5,
                                    fontWeight: FontWeight.w700,
                                  ),
                                ),
                              ),
                            ],
                          ),
                        ],
                      ),
                      const SizedBox(height: 10),

                      ClipRRect(
                        borderRadius: BorderRadius.circular(6),
                        child: LinearProgressIndicator(
                          value: animPct,
                          minHeight: 6,
                          backgroundColor: AppTheme.surfaceBorder,
                          valueColor: AlwaysStoppedAnimation<Color>(category.color),
                        ),
                      ),
                    ],
                  ),
                );
              },
            );
          }),
        ],
      ],
    );
  }
}

class DonutChartPainter extends CustomPainter {
  final List<MapEntry<String, double>> entries;
  final double total;
  final List<CategoryItem> categories;
  final double progress;

  DonutChartPainter({
    required this.entries,
    required this.total,
    required this.categories,
    required this.progress,
  });

  @override
  void paint(Canvas canvas, Size size) {
    if (total <= 0) return;

    final center = Offset(size.width / 2, size.height / 2);
    final radius = size.width / 2 - 12;
    const strokeWidth = 22.0;

    final basePaint = Paint()
      ..color = AppTheme.surfaceBorder.withValues(alpha: 0.35)
      ..style = PaintingStyle.stroke
      ..strokeWidth = strokeWidth;

    canvas.drawCircle(center, radius, basePaint);

    double startAngle = -math.pi / 2;

    for (final entry in entries) {
      final category = categories.firstWhere(
        (c) => c.id == entry.key,
        orElse: () => const CategoryItem(
          id: 'other',
          name: 'Other',
          icon: Icons.category,
          color: Colors.grey,
          type: TransactionType.expense,
        ),
      );

      final sweepAngle = (entry.value / total) * 2 * math.pi * progress;

      if (sweepAngle > 0.09) {
        final glowPaint = Paint()
          ..color = category.color.withValues(alpha: 0.28)
          ..style = PaintingStyle.stroke
          ..strokeWidth = strokeWidth
          ..strokeCap = StrokeCap.round
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 4);

        final paint = Paint()
          ..color = category.color
          ..style = PaintingStyle.stroke
          ..strokeWidth = strokeWidth
          ..strokeCap = StrokeCap.round;

        final arcRect = Rect.fromCircle(center: center, radius: radius);
        canvas.drawArc(arcRect, startAngle + 0.04, sweepAngle - 0.08, false, glowPaint);
        canvas.drawArc(arcRect, startAngle + 0.04, sweepAngle - 0.08, false, paint);
      }

      startAngle += sweepAngle;
    }
  }

  @override
  bool shouldRepaint(covariant DonutChartPainter oldDelegate) {
    return oldDelegate.progress != progress || oldDelegate.total != total;
  }
}

class _MonthlyFlowPoint {
  final String label;
  final double income;
  final double outcome;
  final bool isCurrent;

  const _MonthlyFlowPoint({
    required this.label,
    required this.income,
    required this.outcome,
    required this.isCurrent,
  });
}

/// Smooth dual-line wave chart (acid lime Income + soft lavender Outcome)
/// matching bluppui.jpeg Analytics chart.
class _WaveCashflowPainter extends CustomPainter {
  final List<_MonthlyFlowPoint> points;
  final double progress;
  final bool showIncome;
  final bool showOutcome;
  final String highlightLabel;

  _WaveCashflowPainter({
    required this.points,
    required this.progress,
    required this.showIncome,
    required this.showOutcome,
    required this.highlightLabel,
  });

  @override
  void paint(Canvas canvas, Size size) {
    if (points.length < 2) return;
    final maxVal = points.fold<double>(
      1.0,
      (m, p) => math.max(m, math.max(p.income, p.outcome)),
    );
    final topPad = 28.0;
    final bottomPad = 12.0;
    final chartH = size.height - topPad - bottomPad;
    final stepX = size.width / (points.length - 1);

    List<Offset> toOffsets(double Function(_MonthlyFlowPoint) pick) {
      return List.generate(points.length, (i) {
        final normalized = (pick(points[i]) / maxVal).clamp(0.0, 1.0);
        final y = topPad + chartH * (1.0 - normalized * 0.85 * progress);
        return Offset(i * stepX, y);
      });
    }

    Path smoothPath(List<Offset> pts) {
      final path = Path()..moveTo(pts.first.dx, pts.first.dy);
      for (int i = 0; i < pts.length - 1; i++) {
        final p0 = pts[i];
        final p1 = pts[i + 1];
        final midX = (p0.dx + p1.dx) / 2;
        path.cubicTo(midX, p0.dy, midX, p1.dy, p1.dx, p1.dy);
      }
      return path;
    }

    if (showOutcome) {
      final outcomePts = toOffsets((p) => p.outcome);
      final path = smoothPath(outcomePts);
      final paint = Paint()
        ..color = AppTheme.accentLavender
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.4
        ..strokeCap = StrokeCap.round;
      canvas.drawPath(path, paint);
    }

    if (showIncome) {
      final incomePts = toOffsets((p) => p.income);
      final path = smoothPath(incomePts);

      // Subtle lime vertical glow under active point
      final activePt = incomePts.last;
      final glowRect = Rect.fromLTWH(activePt.dx - 14, activePt.dy, 28, size.height - activePt.dy);
      final glowPaint = Paint()
        ..shader = LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [
            AppTheme.accentLime.withValues(alpha: 0.28),
            AppTheme.accentLime.withValues(alpha: 0.0),
          ],
        ).createShader(glowRect);
      canvas.drawRect(glowRect, glowPaint);

      final linePaint = Paint()
        ..color = AppTheme.accentLime
        ..style = PaintingStyle.stroke
        ..strokeWidth = 2.6
        ..strokeCap = StrokeCap.round;
      canvas.drawPath(path, linePaint);

      // Glowing dot on current month
      canvas.drawCircle(activePt, 7, Paint()..color = AppTheme.accentLime.withValues(alpha: 0.28));
      canvas.drawCircle(activePt, 4, Paint()..color = Colors.white);

      // Lime callout pill
      final tp = TextPainter(
        text: TextSpan(
          text: highlightLabel,
          style: const TextStyle(
            color: Color(0xFF0B0B0D),
            fontSize: 10.5,
            fontWeight: FontWeight.w700,
          ),
        ),
        textDirection: TextDirection.ltr,
      )..layout();
      final pillW = tp.width + 16;
      final pillH = 22.0;
      final pillLeft = (activePt.dx - pillW / 2).clamp(0.0, size.width - pillW);
      final pillTop = (activePt.dy - pillH - 10).clamp(0.0, size.height - pillH);
      final rrect = RRect.fromRectAndRadius(
        Rect.fromLTWH(pillLeft, pillTop, pillW, pillH),
        const Radius.circular(999),
      );
      canvas.drawRRect(rrect, Paint()..color = AppTheme.accentLime);
      tp.paint(canvas, Offset(pillLeft + 8, pillTop + (pillH - tp.height) / 2));
    }
  }

  @override
  bool shouldRepaint(covariant _WaveCashflowPainter oldDelegate) {
    return oldDelegate.progress != progress ||
        oldDelegate.showIncome != showIncome ||
        oldDelegate.showOutcome != showOutcome ||
        oldDelegate.highlightLabel != highlightLabel;
  }
}
