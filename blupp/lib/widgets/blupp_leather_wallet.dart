import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../models/finance_state.dart';
import '../theme/app_theme.dart';

/// Tactile iOS spring-press wrapper: subtle scale + optional tilt straighten on press.
class _EditorialPressable extends StatefulWidget {
  final Widget child;
  final VoidCallback? onTap;
  final double tiltRadians;

  const _EditorialPressable({
    required this.child,
    this.onTap,
    this.tiltRadians = 0.0,
  });

  @override
  State<_EditorialPressable> createState() => _EditorialPressableState();
}

class _EditorialPressableState extends State<_EditorialPressable> {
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
          scale: _pressed && !reduce ? 0.97 : 1.0,
          duration: reduce ? Duration.zero : const Duration(milliseconds: 150),
          curve: const Cubic(0.22, 1.0, 0.36, 1.0),
          child: AnimatedRotation(
            turns: (_pressed || reduce) ? 0.0 : widget.tiltRadians / (2 * 3.14159265),
            duration: reduce ? Duration.zero : const Duration(milliseconds: 220),
            curve: const Cubic(0.22, 1.0, 0.36, 1.0),
            child: widget.child,
          ),
        ),
      ),
    );
  }
}

/// Editorial 2-column Bento Hero matching reference Screen 1:
/// Left bright ivory sparkline insight card + Right smoked espresso wallet card.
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
  int _activeBankIndex = 0;

  void _cycleBank() {
    HapticFeedback.lightImpact();
    final count = widget.state.bankAccounts.length;
    if (count > 1) {
      setState(() => _activeBankIndex = (_activeBankIndex + 1) % count);
    } else {
      widget.onOpenAccounts();
    }
  }

  @override
  Widget build(BuildContext context) {
    final budget = widget.state.monthlySpendingBudget > 0
        ? widget.state.monthlySpendingBudget
        : widget.state.totalIncomeThisMonth;
    final expense = widget.state.totalExpensesThisMonth;
    final spendPct = budget > 0 ? (expense / budget * 100).clamp(0.0, 999.0) : 0.0;
    final leftPct = budget > 0 ? ((budget - expense) / budget * 100).clamp(-99.0, 99.0) : 0.0;

    final banks = widget.state.bankAccounts;
    final safeIdx = banks.isNotEmpty ? _activeBankIndex % banks.length : 0;
    final bank = banks.isNotEmpty ? banks[safeIdx] : null;
    final bankName = bank?.name ?? 'Main Wallet';
    final bankBal = widget.state.isNetWorthHidden
        ? '••••••'
        : AppTheme.formatCurrency(bank?.balance ?? widget.state.totalBankBalance);

    return Stack(
      clipBehavior: Clip.none,
      children: [
        // Subtle warm copper ambient glow behind the bento hero
        Positioned(
          top: -18,
          right: -12,
          child: IgnorePointer(
            child: Container(
              width: 190,
              height: 190,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                gradient: RadialGradient(
                  colors: [
                    AppTheme.accentLime.withValues(alpha: AppTheme.isDark ? 0.20 : 0.10),
                    Colors.transparent,
                  ],
                ),
              ),
            ),
          ),
        ),
        Row(
          children: [
            // Left: High-contrast Warm Ivory sparkline card
            Expanded(
              child: _EditorialPressable(
                onTap: widget.onOpenAccounts,
                child: Container(
                  height: 164,
                  padding: const EdgeInsets.all(16),
                  decoration: BoxDecoration(
                    color: AppTheme.cream,
                    borderRadius: BorderRadius.circular(24),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(alpha: AppTheme.isDark ? 0.30 : 0.06),
                        blurRadius: 18,
                        offset: const Offset(0, 8),
                      ),
                    ],
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      // Sparkline + floating copper badge
                      SizedBox(
                        height: 58,
                        child: Stack(
                          clipBehavior: Clip.none,
                          children: [
                            Positioned.fill(
                              child: CustomPaint(
                                painter: _CopperSparklinePainter(color: AppTheme.accentLime),
                              ),
                            ),
                            Positioned(
                              right: -4,
                              bottom: 0,
                              child: Container(
                                padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
                                decoration: BoxDecoration(
                                  color: AppTheme.accentLime,
                                  borderRadius: BorderRadius.circular(999),
                                  boxShadow: [
                                    BoxShadow(
                                      color: AppTheme.accentLime.withValues(alpha: 0.35),
                                      blurRadius: 10,
                                      offset: const Offset(0, 3),
                                    ),
                                  ],
                                ),
                                child: Text(
                                  '${leftPct >= 0 ? '+' : ''}${leftPct.toStringAsFixed(1)}%',
                                  style: const TextStyle(
                                    color: Colors.white,
                                    fontSize: 11,
                                    fontWeight: FontWeight.w700,
                                  ),
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                      Text(
                        budget > 0
                            ? 'You spend ${spendPct.toStringAsFixed(0)}% of monthly budget'
                            : 'Track your daily spending pace',
                        maxLines: 3,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(
                          color: AppTheme.ink,
                          fontSize: 13.5,
                          fontWeight: FontWeight.w700,
                          height: 1.25,
                          letterSpacing: -0.2,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            const SizedBox(width: 12),
            // Right: Smoked Espresso wallet card (tap to cycle wallets)
            Expanded(
              child: _EditorialPressable(
                onTap: _cycleBank,
                child: Container(
                  height: 164,
                  padding: const EdgeInsets.all(16),
                  decoration: BoxDecoration(
                    color: AppTheme.isDark ? const Color(0xFF231711) : const Color(0xFF211510),
                    borderRadius: BorderRadius.circular(24),
                    border: Border.all(
                      color: const Color(0x1AF5E6D3),
                      width: 1,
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
                          color: AppTheme.accentLime.withValues(alpha: 0.16),
                          shape: BoxShape.circle,
                        ),
                        child: const Icon(
                          Icons.account_balance_wallet_rounded,
                          color: AppTheme.accentLime,
                          size: 15,
                        ),
                      ),
                      AnimatedSwitcher(
                        duration: MediaQuery.disableAnimationsOf(context)
                            ? Duration.zero
                            : const Duration(milliseconds: 320),
                        switchInCurve: const Cubic(0.16, 1.0, 0.3, 1.0),
                        switchOutCurve: Curves.easeIn,
                        transitionBuilder: (child, anim) => FadeTransition(
                          opacity: anim,
                          child: SlideTransition(
                            position: Tween<Offset>(
                              begin: const Offset(0.08, 0),
                              end: Offset.zero,
                            ).animate(anim),
                            child: ScaleTransition(
                              scale: Tween<double>(begin: 0.92, end: 1.0).animate(anim),
                              child: child,
                            ),
                          ),
                        ),
                        child: Column(
                          key: ValueKey(bankName),
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              bankName,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(
                                color: AppTheme.cream,
                                fontSize: 14.5,
                                fontWeight: FontWeight.w700,
                                letterSpacing: -0.2,
                              ),
                            ),
                            const SizedBox(height: 3),
                            Text(
                              banks.length > 1
                                  ? 'Wallet ${safeIdx + 1} of ${banks.length}'
                                  : 'Active wallet',
                              style: const TextStyle(
                                color: Color(0xFF9E8C80),
                                fontSize: 11,
                              ),
                            ),
                          ],
                        ),
                      ),
                      Text(
                        bankBal,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: AppTheme.serifDisplay(
                          size: 18,
                          color: AppTheme.cream,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ],
        ),
      ],
    );
  }
}

class _CopperSparklinePainter extends CustomPainter {
  final Color color;
  _CopperSparklinePainter({required this.color});

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..strokeWidth = 2.0
      ..style = PaintingStyle.stroke
      ..strokeCap = StrokeCap.round
      ..strokeJoin = StrokeJoin.round;

    final pts = [
      Offset(0, size.height * 0.72),
      Offset(size.width * 0.15, size.height * 0.80),
      Offset(size.width * 0.28, size.height * 0.50),
      Offset(size.width * 0.44, size.height * 0.56),
      Offset(size.width * 0.62, size.height * 0.26),
      Offset(size.width * 0.78, size.height * 0.34),
      Offset(size.width * 0.96, size.height * 0.14),
    ];

    final path = Path()..moveTo(pts.first.dx, pts.first.dy);
    for (int i = 1; i < pts.length; i++) {
      final prev = pts[i - 1];
      final curr = pts[i];
      final mid = Offset((prev.dx + curr.dx) / 2, (prev.dy + curr.dy) / 2);
      path.quadraticBezierTo(prev.dx, prev.dy, mid.dx, mid.dy);
    }
    path.lineTo(pts.last.dx, pts.last.dy);
    canvas.drawPath(path, paint);
  }

  @override
  bool shouldRepaint(covariant _CopperSparklinePainter oldDelegate) =>
      oldDelegate.color != color;
}

/// Editorial stacked & subtly tilted category cards matching reference Screen 1:
/// Warm Ivory card -> Smoked Espresso card -> Burnt Copper-Rose Gradient card.
/// Shows real live totals & expressive percentages from FinanceState.
class BluppAccountTilesStrip extends StatelessWidget {
  final FinanceState state;
  final int selectedIndex;
  final ValueChanged<int> onSelect;

  const BluppAccountTilesStrip({
    super.key,
    required this.state,
    required this.selectedIndex,
    required this.onSelect,
  });

  @override
  Widget build(BuildContext context) {
    final banksTotal = state.totalBankBalance;
    final invTotal = state.totalInvestmentsAndSavings;
    final grossAssets = (banksTotal + invTotal).clamp(1.0, double.infinity);
    final bankPct = ((banksTotal / grossAssets) * 100).clamp(0.0, 100.0).round();
    final invPct = ((invTotal / grossAssets) * 100).clamp(0.0, 100.0).round();

    final budget = state.monthlySpendingBudget > 0
        ? state.monthlySpendingBudget
        : state.totalIncomeThisMonth;
    final spent = state.totalExpensesThisMonth;
    final pacePct = budget > 0 ? ((spent / budget) * 100).clamp(0.0, 999.0).round() : 0;

    final hidden = state.isNetWorthHidden;

    final cards = [
      (
        title: 'Main Wallets',
        subtitle: hidden ? 'Total: ••••••' : 'Total: ${AppTheme.formatCurrency(banksTotal)}',
        pct: '$bankPct',
        tilt: 0.015,
        gradient: const LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [Color(0xFFF7F3ED), Color(0xFFDDD6CC)],
        ),
        textColor: AppTheme.ink,
        subColor: const Color(0xFF6B5A50),
        numColor: AppTheme.ink,
        pctColor: const Color(0xFF8C7B70),
      ),
      (
        title: 'Investments',
        subtitle: hidden ? 'Total: ••••••' : 'Total: ${AppTheme.formatCurrency(invTotal)}',
        pct: '$invPct',
        tilt: -0.012,
        gradient: const LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [Color(0xFF281B14), Color(0xFF1A100B)],
        ),
        textColor: AppTheme.cream,
        subColor: const Color(0xFF9E8C80),
        numColor: AppTheme.cream,
        pctColor: const Color(0xFF6E5E54),
      ),
      (
        title: 'Monthly Pace',
        subtitle: hidden ? 'Spent: ••••••' : 'Spent: ${AppTheme.formatCurrency(spent)}',
        pct: '$pacePct',
        tilt: 0.010,
        gradient: const LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [Color(0xFFC46B5C), Color(0xFFE88B42)],
        ),
        textColor: Colors.white,
        subColor: Colors.white70,
        numColor: Colors.white,
        pctColor: Colors.white60,
      ),
    ];

    return Column(
      children: List.generate(cards.length, (index) {
        final c = cards[index];
        final isSelected = selectedIndex == index;
        return Padding(
          padding: EdgeInsets.only(bottom: index == cards.length - 1 ? 0 : 10),
          child: _EditorialPressable(
            tiltRadians: isSelected ? 0.0 : c.tilt,
            onTap: () => onSelect(index),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 18),
              decoration: BoxDecoration(
                gradient: c.gradient,
                borderRadius: BorderRadius.circular(24),
                border: Border.all(
                  color: isSelected
                      ? AppTheme.accentLime.withValues(alpha: 0.70)
                      : Colors.white.withValues(alpha: 0.08),
                  width: isSelected ? 1.4 : 0.8,
                ),
                boxShadow: [
                  BoxShadow(
                    color: Colors.black.withValues(alpha: AppTheme.isDark ? 0.30 : 0.08),
                    blurRadius: 16,
                    offset: const Offset(0, 6),
                  ),
                ],
              ),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          c.title,
                          style: TextStyle(
                            color: c.textColor,
                            fontSize: 16.5,
                            fontWeight: FontWeight.w700,
                            letterSpacing: -0.3,
                          ),
                        ),
                        const SizedBox(height: 3),
                        Text(
                          c.subtitle,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: c.subColor,
                            fontSize: 12,
                            fontWeight: FontWeight.w500,
                          ),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(width: 12),
                  Text.rich(
                    TextSpan(
                      children: [
                        TextSpan(
                          text: c.pct,
                          style: AppTheme.serifDisplay(
                            size: 34,
                            weight: FontWeight.w800,
                            color: c.numColor,
                            letterSpacing: -1.4,
                          ),
                        ),
                        TextSpan(
                          text: '%',
                          style: AppTheme.serifDisplay(
                            size: 24,
                            weight: FontWeight.w700,
                            color: c.pctColor,
                            letterSpacing: -0.5,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        );
      }),
    );
  }
}

/// Editorial Cashflow Hero Card matching reference Screen 2:
/// Dark espresso container + glowing amber orb + sculptural Playfair percentage + ivory pill CTA.
class BluppCashflowCard extends StatelessWidget {
  final FinanceState state;
  final VoidCallback onOpenAnalytics;

  const BluppCashflowCard({
    super.key,
    required this.state,
    required this.onOpenAnalytics,
  });

  @override
  Widget build(BuildContext context) {
    final income = state.totalIncomeThisMonth;
    final expense = state.totalExpensesThisMonth;
    final retainedPct = income > 0
        ? (((income - expense) / income) * 100).clamp(0.0, 100.0).round()
        : 0;

    return _EditorialPressable(
      onTap: onOpenAnalytics,
      child: Container(
        padding: const EdgeInsets.all(20),
        decoration: BoxDecoration(
          color: AppTheme.isDark ? const Color(0xFF1F140E) : const Color(0xFF211510),
          borderRadius: BorderRadius.circular(28),
          border: Border.all(color: const Color(0x1AF5E6D3), width: 1),
          boxShadow: [
            BoxShadow(
              color: Colors.black.withValues(alpha: 0.25),
              blurRadius: 20,
              offset: const Offset(0, 8),
            ),
          ],
        ),
        child: Column(
          children: [
            // Glowing sunset amber orb (signature motif from Screen 2)
            Container(
              width: 34,
              height: 34,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                gradient: const LinearGradient(
                  begin: Alignment.topCenter,
                  end: Alignment.bottomCenter,
                  colors: [Color(0xFFF6C26B), Color(0xFFE58545)],
                ),
                boxShadow: [
                  BoxShadow(
                    color: AppTheme.accentLime.withValues(alpha: 0.45),
                    blurRadius: 18,
                    spreadRadius: 2,
                  ),
                ],
              ),
            ),
            const SizedBox(height: 10),
            // Sculptural Playfair percentage (`81` ivory + `%` muted taupe)
            Text.rich(
              TextSpan(
                children: [
                  TextSpan(
                    text: '$retainedPct',
                    style: AppTheme.serifDisplay(
                      size: 56,
                      color: AppTheme.cream,
                      letterSpacing: -2.0,
                    ),
                  ),
                  TextSpan(
                    text: '%',
                    style: AppTheme.serifDisplay(
                      size: 52,
                      color: const Color(0xFF6E5E54),
                      letterSpacing: -1.0,
                    ),
                  ),
                ],
              ),
            ),
            const Text(
              'Monthly cashflow retained',
              style: TextStyle(
                color: Color(0xFF9E8C80),
                fontSize: 12.5,
                fontWeight: FontWeight.w500,
              ),
            ),
            const SizedBox(height: 18),
            Row(
              children: [
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      const Text(
                        'Income',
                        style: TextStyle(color: Color(0xFF9E8C80), fontSize: 11.5),
                      ),
                      const SizedBox(height: 2),
                      Text(
                        state.isNetWorthHidden ? '••••' : AppTheme.formatCurrency(income),
                        style: AppTheme.serifDisplay(size: 18, color: AppTheme.cream),
                      ),
                    ],
                  ),
                ),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: [
                      const Text(
                        'Expenses',
                        style: TextStyle(color: Color(0xFF9E8C80), fontSize: 11.5),
                      ),
                      const SizedBox(height: 2),
                      Text(
                        state.isNetWorthHidden ? '••••' : AppTheme.formatCurrency(expense),
                        style: AppTheme.serifDisplay(size: 18, color: AppTheme.accentLime),
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: 18),
            // Editorial pill CTA matching Screen 2 bottom bar
            Container(
              height: 48,
              padding: const EdgeInsets.symmetric(horizontal: 6),
              decoration: BoxDecoration(
                color: const Color(0xFF2D1E17),
                borderRadius: BorderRadius.circular(999),
              ),
              child: Row(
                children: [
                  Container(
                    width: 36,
                    height: 36,
                    decoration: const BoxDecoration(
                      color: AppTheme.cream,
                      shape: BoxShape.circle,
                    ),
                    child: const Icon(
                      Icons.auto_graph_rounded,
                      color: AppTheme.accentLime,
                      size: 18,
                    ),
                  ),
                  const Expanded(
                    child: Center(
                      child: Text(
                        'Open Analytics',
                        style: TextStyle(
                          color: AppTheme.cream,
                          fontSize: 13.5,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                    ),
                  ),
                  const Padding(
                    padding: EdgeInsets.only(right: 12),
                    child: Icon(
                      Icons.arrow_forward_rounded,
                      color: Color(0xFF9E8C80),
                      size: 18,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
