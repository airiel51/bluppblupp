import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../models/finance_state.dart';
import '../theme/app_theme.dart';

/// Tactile iOS spring-press wrapper: subtle 0.97 scale down on press.
class _SpringPressable extends StatefulWidget {
  final Widget child;
  final VoidCallback? onTap;
  final double pressedScale;

  const _SpringPressable({
    required this.child,
    this.onTap,
    this.pressedScale = 0.97,
  });

  @override
  State<_SpringPressable> createState() => _SpringPressableState();
}

class _SpringPressableState extends State<_SpringPressable> {
  bool _pressed = false;

  @override
  Widget build(BuildContext context) {
    final reduce = MediaQuery.disableAnimationsOf(context);
    return MouseRegion(
      cursor: widget.onTap != null ? SystemMouseCursors.click : MouseCursor.defer,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTapDown: (_) => setState(() => _pressed = true),
        onTapUp: (_) {
          setState(() => _pressed = false);
          HapticFeedback.selectionClick();
          widget.onTap?.call();
        },
        onTapCancel: () => setState(() => _pressed = false),
        child: AnimatedScale(
          scale: _pressed && !reduce ? widget.pressedScale : 1.0,
          duration: reduce ? Duration.zero : const Duration(milliseconds: 140),
          curve: const Cubic(0.22, 1.0, 0.36, 1.0),
          child: widget.child,
        ),
      ),
    );
  }
}

/// Signature tactile leather cardholder with interactive animated metallic cards.
class BluppLeatherWallet extends StatefulWidget {
  final FinanceState state;
  final VoidCallback onOpenAccounts;

  const BluppLeatherWallet({
    super.key,
    required this.state,
    required this.onOpenAccounts,
  });

  @override
  State<BluppLeatherWallet> createState() => _BluppLeatherWalletState();
}

class _BluppLeatherWalletState extends State<BluppLeatherWallet> {
  int _activeIndex = 0;
  bool _lifted = false;

  void _cycleCard() {
    HapticFeedback.lightImpact();
    final count = widget.state.bankAccounts.length;
    setState(() {
      if (count > 1) {
        _activeIndex = (_activeIndex + 1) % count;
      }
      _lifted = !_lifted;
    });
  }

  @override
  Widget build(BuildContext context) {
    final reduce = MediaQuery.disableAnimationsOf(context);
    final banks = widget.state.bankAccounts;
    final hasBanks = banks.isNotEmpty;
    final safeIdx = hasBanks ? _activeIndex % banks.length : 0;
    final frontBank = hasBanks ? banks[safeIdx] : null;
    final backBank = banks.length > 1 ? banks[(safeIdx + 1) % banks.length] : null;

    final frontName = frontBank?.name ?? 'Blupp Main';
    final frontBalance = frontBank != null
        ? (widget.state.isNetWorthHidden ? '••••••' : AppTheme.formatCurrency(frontBank.balance))
        : (widget.state.isNetWorthHidden ? '••••••' : AppTheme.formatCurrency(widget.state.totalBankBalance));
    final backName = backBank?.name ?? 'Savings Vault';

    return _SpringPressable(
      onTap: _cycleCard,
      pressedScale: 0.985,
      child: SizedBox(
        height: 224,
        width: double.infinity,
        child: Stack(
          alignment: Alignment.bottomCenter,
          clipBehavior: Clip.none,
          children: [
            // Soft ambient floor shadow
            Positioned(
              bottom: 6,
              left: 24,
              right: 24,
              child: Container(
                height: 24,
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(32),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.black.withValues(alpha: AppTheme.isDark ? 0.55 : 0.18),
                      blurRadius: 28,
                      spreadRadius: 2,
                    ),
                  ],
                ),
              ),
            ),

            // Back brushed-silver card
            AnimatedPositioned(
              duration: reduce ? Duration.zero : const Duration(milliseconds: 360),
              curve: Curves.easeOutBack,
              top: _lifted ? 0 : 8,
              left: 16,
              right: 16,
              height: 112,
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 12),
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(20),
                  gradient: const LinearGradient(
                    begin: Alignment.topLeft,
                    end: Alignment.bottomRight,
                    colors: [
                      Color(0xFFF3F4F6),
                      Color(0xFFD5D8DF),
                      Color(0xFFE5E7EB),
                    ],
                  ),
                  border: Border.all(
                    color: Colors.white.withValues(alpha: 0.75),
                    width: 1,
                  ),
                ),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      backName,
                      style: const TextStyle(
                        color: Color(0xFF4B5563),
                        fontSize: 12,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                    const Text(
                      'Vault',
                      style: TextStyle(
                        color: Color(0xFF6B7280),
                        fontSize: 11,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ],
                ),
              ),
            ),

            // Front brushed rose-gold / champagne card
            AnimatedPositioned(
              duration: reduce ? Duration.zero : const Duration(milliseconds: 380),
              curve: Curves.easeOutBack,
              top: _lifted ? 18 : 30,
              left: 10,
              right: 10,
              height: 126,
              child: Container(
                padding: const EdgeInsets.fromLTRB(22, 16, 22, 14),
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(22),
                  gradient: const LinearGradient(
                    begin: Alignment.topLeft,
                    end: Alignment.bottomRight,
                    stops: [0.0, 0.42, 0.68, 1.0],
                    colors: [
                      Color(0xFFD8B899),
                      Color(0xFFF7E9DA),
                      Color(0xFFE3C2A8),
                      Color(0xFFCBA285),
                    ],
                  ),
                  border: Border.all(
                    color: Colors.white.withValues(alpha: 0.65),
                    width: 1.2,
                  ),
                  boxShadow: [
                    BoxShadow(
                      color: Colors.black.withValues(alpha: 0.14),
                      blurRadius: 16,
                      offset: const Offset(0, -4),
                    ),
                  ],
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Expanded(
                          child: Text(
                            frontName,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: const TextStyle(
                              color: Color(0xFF3E2B22),
                              fontSize: 20,
                              fontWeight: FontWeight.w700,
                              letterSpacing: -0.5,
                            ),
                          ),
                        ),
                        const Text(
                          'Personal',
                          style: TextStyle(
                            color: Color(0xFF5C4438),
                            fontSize: 12.5,
                            fontWeight: FontWeight.w500,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 6),
                    Text(
                      frontBalance,
                      style: AppTheme.numeric(
                        size: 16,
                        weight: FontWeight.w600,
                        color: const Color(0xFF3E2B22).withValues(alpha: 0.85),
                      ),
                    ),
                  ],
                ),
              ),
            ),

            // Front espresso leather pocket
            Positioned(
              bottom: 0,
              left: 0,
              right: 0,
              height: 128,
              child: Container(
                decoration: BoxDecoration(
                  borderRadius: const BorderRadius.only(
                    topLeft: Radius.circular(18),
                    topRight: Radius.circular(18),
                    bottomLeft: Radius.circular(30),
                    bottomRight: Radius.circular(30),
                  ),
                  gradient: const LinearGradient(
                    begin: Alignment.topCenter,
                    end: Alignment.bottomCenter,
                    colors: [
                      AppTheme.leatherMid,
                      Color(0xFF352824),
                      AppTheme.leatherDark,
                    ],
                  ),
                  border: Border.all(
                    color: Colors.white.withValues(alpha: 0.08),
                    width: 1,
                  ),
                ),
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    // Subtle top leather lip highlight
                    Positioned(
                      top: 0,
                      left: 16,
                      right: 16,
                      child: Container(
                        height: 2,
                        decoration: BoxDecoration(
                          gradient: LinearGradient(
                            colors: [
                              Colors.white.withValues(alpha: 0.0),
                              Colors.white.withValues(alpha: 0.14),
                              Colors.white.withValues(alpha: 0.0),
                            ],
                          ),
                        ),
                      ),
                    ),
                    // Inner stitched border frame
                    Positioned.fill(
                      child: Padding(
                        padding: const EdgeInsets.all(7),
                        child: Container(
                          decoration: BoxDecoration(
                            borderRadius: const BorderRadius.only(
                              topLeft: Radius.circular(13),
                              topRight: Radius.circular(13),
                              bottomLeft: Radius.circular(24),
                              bottomRight: Radius.circular(24),
                            ),
                            border: Border.all(
                              color: Colors.black.withValues(alpha: 0.25),
                              width: 1,
                            ),
                          ),
                        ),
                      ),
                    ),
                    // Embossed center leather emblem + tap hint
                    Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      children: [
                        Container(
                          width: 46,
                          height: 28,
                          decoration: BoxDecoration(
                            borderRadius: BorderRadius.circular(14),
                            color: AppTheme.leatherDark.withValues(alpha: 0.55),
                            border: Border.all(
                              color: Colors.white.withValues(alpha: 0.09),
                              width: 1,
                            ),
                            boxShadow: [
                              BoxShadow(
                                color: Colors.black.withValues(alpha: 0.40),
                                blurRadius: 8,
                                offset: const Offset(0, 3),
                              ),
                            ],
                          ),
                          child: Center(
                            child: Container(
                              width: 24,
                              height: 10,
                              decoration: BoxDecoration(
                                borderRadius: BorderRadius.circular(6),
                                border: Border.all(
                                  color: Colors.white.withValues(alpha: 0.16),
                                  width: 1.5,
                                ),
                              ),
                            ),
                          ),
                        ),
                        const SizedBox(height: 12),
                        GestureDetector(
                          onTap: widget.onOpenAccounts,
                          child: Text(
                            banks.length > 1
                                ? '${safeIdx + 1}/${banks.length} wallets · tap to cycle'
                                : 'Tap to manage wallets',
                            style: TextStyle(
                              color: Colors.white.withValues(alpha: 0.45),
                              fontSize: 11,
                              fontWeight: FontWeight.w500,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// Horizontal account category tiles matching reference (`Main Account`, `Investment`, `Loans`).
class BluppAccountTilesStrip extends StatelessWidget {
  final int selectedIndex;
  final ValueChanged<int> onSelect;

  const BluppAccountTilesStrip({
    super.key,
    required this.selectedIndex,
    required this.onSelect,
  });

  @override
  Widget build(BuildContext context) {
    final items = [
      (Icons.wallet_rounded, 'Main Account', AppTheme.charcoalActive),
      (Icons.pie_chart_rounded, 'Investment', const Color(0xFFC59B5F)),
      (Icons.percent_rounded, 'Loans & Bills', const Color(0xFF7A7A82)),
      (Icons.savings_rounded, 'Savings', AppTheme.iosGreen),
    ];

    return SizedBox(
      height: 92,
      child: ListView.separated(
        scrollDirection: Axis.horizontal,
        physics: const BouncingScrollPhysics(),
        itemCount: items.length,
        separatorBuilder: (_, _) => const SizedBox(width: 10),
        itemBuilder: (context, index) {
          final (icon, label, tint) = items[index];
          final active = index == selectedIndex;
          return _SpringPressable(
            onTap: () => onSelect(index),
            child: AnimatedContainer(
              duration: MediaQuery.disableAnimationsOf(context)
                  ? Duration.zero
                  : AppTheme.motionBase,
              curve: AppTheme.easeOut,
              width: active ? 132 : 112,
              padding: const EdgeInsets.all(14),
              decoration: BoxDecoration(
                color: active
                    ? (AppTheme.isDark ? Colors.white : AppTheme.charcoalActive)
                    : AppTheme.surface,
                borderRadius: BorderRadius.circular(20),
                border: Border.all(
                  color: active
                      ? Colors.transparent
                      : AppTheme.surfaceBorder.withValues(alpha: 0.7),
                  width: 0.8,
                ),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Container(
                    width: 30,
                    height: 30,
                    decoration: BoxDecoration(
                      color: active
                          ? (AppTheme.isDark
                              ? Colors.black.withValues(alpha: 0.10)
                              : Colors.white.withValues(alpha: 0.14))
                          : (AppTheme.isDark ? AppTheme.surfaceLight : Colors.white),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: Icon(
                      icon,
                      size: 16,
                      color: active
                          ? (AppTheme.isDark ? AppTheme.ink : Colors.white)
                          : tint,
                    ),
                  ),
                  Text(
                    label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: active
                          ? (AppTheme.isDark ? AppTheme.ink : Colors.white)
                          : AppTheme.textPrimary,
                      fontSize: 13,
                      fontWeight: active ? FontWeight.w600 : FontWeight.w500,
                      letterSpacing: -0.2,
                    ),
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
  }
}

/// Crisp Cashflow card matching reference: Income (blue progress slider) + Outcome (tick meter).
class BluppCashflowCard extends StatelessWidget {
  final FinanceState state;
  final VoidCallback onOpenAnalytics;

  const BluppCashflowCard({
    super.key,
    required this.state,
    required this.onOpenAnalytics,
  });

  Widget _splitCurrency(double amount, {bool hidden = false}) {
    if (hidden) {
      return Text(
        '••••••',
        style: AppTheme.numeric(size: 18, weight: FontWeight.w700),
      );
    }
    final formatted = AppTheme.formatCurrency(amount);
    final dotIdx = formatted.lastIndexOf('.');
    if (dotIdx == -1) {
      return Text(
        formatted,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: AppTheme.numeric(size: 18, weight: FontWeight.w700),
      );
    }
    return Text.rich(
      TextSpan(
        children: [
          TextSpan(
            text: formatted.substring(0, dotIdx),
            style: AppTheme.numeric(size: 18, weight: FontWeight.w700),
          ),
          TextSpan(
            text: formatted.substring(dotIdx),
            style: AppTheme.numeric(
              size: 18,
              weight: FontWeight.w600,
              color: AppTheme.textMuted,
            ),
          ),
        ],
      ),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
    );
  }

  @override
  Widget build(BuildContext context) {
    final income = state.totalIncomeThisMonth;
    final expense = state.totalExpensesThisMonth;
    final total = (income + expense).clamp(1.0, double.infinity);
    final incomeRatio = (income / total).clamp(0.08, 0.95);
    final savingsRate = income > 0 ? ((income - expense) / income * 100).clamp(-99.0, 99.0) : 0.0;
    final expenseRate = income > 0 ? (expense / income * 100).clamp(0.0, 99.0) : 0.0;

    return _SpringPressable(
      onTap: onOpenAnalytics,
      pressedScale: 0.985,
      child: Container(
        padding: const EdgeInsets.all(18),
        decoration: BoxDecoration(
          color: AppTheme.surface,
          borderRadius: BorderRadius.circular(24),
          border: Border.all(
            color: AppTheme.surfaceBorder.withValues(alpha: 0.7),
            width: 0.8,
          ),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'Cashflow',
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 15,
                    fontWeight: FontWeight.w600,
                    letterSpacing: -0.2,
                  ),
                ),
                Container(
                  width: 28,
                  height: 28,
                  decoration: BoxDecoration(
                    color: AppTheme.isDark ? AppTheme.surfaceLight : const Color(0xFFE8E8ED),
                    shape: BoxShape.circle,
                  ),
                  child: Icon(
                    Icons.play_arrow_rounded,
                    size: 16,
                    color: AppTheme.textSecondary,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 14),
            Row(
              children: [
                // Left column: Income
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      _splitCurrency(income, hidden: state.isNetWorthHidden),
                      const SizedBox(height: 6),
                      Row(
                        children: [
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                            decoration: BoxDecoration(
                              color: AppTheme.iosGreen,
                              borderRadius: BorderRadius.circular(999),
                            ),
                            child: Text(
                              '▲ ${savingsRate.abs().toStringAsFixed(0)}%',
                              style: const TextStyle(
                                color: Colors.white,
                                fontSize: 10,
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                          ),
                          const SizedBox(width: 6),
                          Flexible(
                            child: Text(
                              'this month',
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                color: AppTheme.textMuted,
                                fontSize: 11,
                              ),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 12),
                      // Sky-blue progress slider bar
                      LayoutBuilder(
                        builder: (context, c) {
                          final fillW = (c.maxWidth * incomeRatio).clamp(18.0, c.maxWidth);
                          return Stack(
                            alignment: Alignment.centerLeft,
                            children: [
                              Container(
                                height: 8,
                                width: c.maxWidth,
                                decoration: BoxDecoration(
                                  color: AppTheme.isDark
                                      ? AppTheme.surfaceLight
                                      : const Color(0xFFE5E5EA),
                                  borderRadius: BorderRadius.circular(999),
                                ),
                              ),
                              AnimatedContainer(
                                duration: MediaQuery.disableAnimationsOf(context)
                                    ? Duration.zero
                                    : const Duration(milliseconds: 420),
                                curve: AppTheme.easeOut,
                                height: 8,
                                width: fillW,
                                decoration: BoxDecoration(
                                  color: AppTheme.iosBlue,
                                  borderRadius: BorderRadius.circular(999),
                                ),
                              ),
                              AnimatedPositioned(
                                duration: MediaQuery.disableAnimationsOf(context)
                                    ? Duration.zero
                                    : const Duration(milliseconds: 420),
                                curve: AppTheme.easeOut,
                                left: (fillW - 10).clamp(0.0, c.maxWidth - 12),
                                child: Container(
                                  width: 12,
                                  height: 12,
                                  decoration: BoxDecoration(
                                    color: AppTheme.iosBlue,
                                    shape: BoxShape.circle,
                                    border: Border.all(color: Colors.white, width: 2),
                                  ),
                                ),
                              ),
                            ],
                          );
                        },
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 16),
                // Right column: Expense
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      _splitCurrency(expense, hidden: state.isNetWorthHidden),
                      const SizedBox(height: 6),
                      Row(
                        children: [
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                            decoration: BoxDecoration(
                              color: AppTheme.textSecondary,
                              borderRadius: BorderRadius.circular(999),
                            ),
                            child: Text(
                              '▼ ${expenseRate.toStringAsFixed(0)}%',
                              style: const TextStyle(
                                color: Colors.white,
                                fontSize: 10,
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                          ),
                          const SizedBox(width: 6),
                          Flexible(
                            child: Text(
                              'of income',
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                color: AppTheme.textMuted,
                                fontSize: 11,
                              ),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 12),
                      // Subtle vertical tick meter matching reference
                      SizedBox(
                        height: 12,
                        child: Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: List.generate(18, (i) {
                            final activeTicks = (expenseRate / 100 * 18).round();
                            return Container(
                              width: 2.5,
                              height: 10,
                              decoration: BoxDecoration(
                                color: i < activeTicks
                                    ? AppTheme.textSecondary.withValues(alpha: 0.55)
                                    : (AppTheme.isDark
                                        ? AppTheme.surfaceLight
                                        : const Color(0xFFDCDCE2)),
                                borderRadius: BorderRadius.circular(2),
                              ),
                            );
                          }),
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
