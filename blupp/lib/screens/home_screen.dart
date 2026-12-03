import 'dart:math' as math;
import 'package:flutter/material.dart';
import '../models/finance_state.dart';
import '../theme/app_theme.dart';
import '../widgets/blupp_states.dart';
import '../widgets/blupp_forms.dart';
import '../widgets/ai_receipt_scanner_sheet.dart';
import '../widgets/blupp_mobile_menu.dart';
import '../widgets/blupp_scroll_progress.dart';
import '../widgets/blupp_bank_wallet.dart';
import '../widgets/blupp_leather_wallet.dart';
import '../services/universal_face_id/universal_face_id.dart';
import '../widgets/add_transaction_modal.dart';
import '../widgets/blupp_ui.dart';
import 'calendar_screen.dart';
import 'fomo_screen.dart';

class HomeScreen extends StatefulWidget {
  final FinanceState state;
  final Function(int) onNavigateTab;

  const HomeScreen({
    super.key,
    required this.state,
    required this.onNavigateTab,
  });

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  final ScrollController _scrollController = ScrollController();
  final GlobalKey _accountsSectionKey = GlobalKey();
  int _selectedWalletTile = 0;

  FinanceState get state => widget.state;
  Function(int) get onNavigateTab => widget.onNavigateTab;

  @override
  void dispose() {
    _scrollController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final screenWidth = MediaQuery.of(context).size.width;
    final isWide = screenWidth >= 1080 && state.isFullScreenLayout;
    final horizontalPadding = state.isFullScreenLayout
        ? (screenWidth > 1440 ? 44.0 : (screenWidth > 1100 ? 32.0 : 20.0))
        : 20.0;

    return Scaffold(
      backgroundColor: AppTheme.background,
      body: SafeArea(
        child: Stack(
          children: [
            RefreshIndicator(
              color: AppTheme.primaryTeal,
              onRefresh: () => state.refreshData(),
              child: SingleChildScrollView(
                controller: _scrollController,
                physics: const AlwaysScrollableScrollPhysics(),
                padding: EdgeInsets.symmetric(horizontal: horizontalPadding, vertical: 16),
                child: Center(
                    child: ConstrainedBox(
                    constraints: BoxConstraints(
                      maxWidth: state.isFullScreenLayout ? 1380.0 : 1080.0,
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        // Top App Bar / Greeting
                        _buildHeader(context),
                        const SizedBox(height: 20),

                        if (isWide)
                          // Wide Screen 2-Column Balanced Dashboard for Web
                          Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              // Left Column: Net Worth Hero, Action Strip, Safe to Spend, Coming Up
                              Expanded(
                                flex: 6,
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    _buildNetWorthHeroCard(context),
                                    const SizedBox(height: 18),
                                    BluppLeatherWallet(
                                      state: state,
                                      onOpenAccounts: () {
                                        final ctx = _accountsSectionKey.currentContext;
                                        if (ctx != null) {
                                          Scrollable.ensureVisible(
                                            ctx,
                                            duration: const Duration(milliseconds: 420),
                                            curve: Curves.easeOutCubic,
                                          );
                                        }
                                      },
                                    ),
                                    const SizedBox(height: 18),
                                    BluppAccountTilesStrip(
                                      state: state,
                                      selectedIndex: _selectedWalletTile,
                                      onSelect: (i) {
                                        setState(() => _selectedWalletTile = i);
                                        if (i == 2) {
                                          onNavigateTab(2);
                                        } else {
                                          final ctx = _accountsSectionKey.currentContext;
                                          if (ctx != null) {
                                            Scrollable.ensureVisible(
                                              ctx,
                                              duration: const Duration(milliseconds: 380),
                                              curve: Curves.easeOutCubic,
                                            );
                                          }
                                        }
                                      },
                                    ),
                                    const SizedBox(height: 20),
                                    _buildActionStrip(context),
                                    const SizedBox(height: 24),
                                    _buildComingUpSection(context),
                                  ],
                                ),
                              ),
                              const SizedBox(width: 28),
                              // Right Column: Accounts overview + Recent Activity
                              Expanded(
                                flex: 6,
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    KeyedSubtree(
                                      key: _accountsSectionKey,
                                      child: _buildAccountsStrip(context),
                                    ),
                                    const SizedBox(height: 28),
                                    _buildRecentTransactionsSection(context),
                                  ],
                                ),
                              ),
                            ],
                          )
                        else
                          // Mobile single-column: Balance -> Leather Wallet -> Tiles -> Cashflow -> Actions -> Details
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              _buildNetWorthHeroCard(context),
                              const SizedBox(height: 18),
                              BluppLeatherWallet(
                                state: state,
                                onOpenAccounts: () {
                                  final ctx = _accountsSectionKey.currentContext;
                                  if (ctx != null) {
                                    Scrollable.ensureVisible(
                                      ctx,
                                      duration: const Duration(milliseconds: 420),
                                      curve: Curves.easeOutCubic,
                                    );
                                  }
                                },
                              ),
                              const SizedBox(height: 18),
                              BluppAccountTilesStrip(
                                state: state,
                                selectedIndex: _selectedWalletTile,
                                onSelect: (i) {
                                  setState(() => _selectedWalletTile = i);
                                  if (i == 2) {
                                    onNavigateTab(2);
                                  } else {
                                    final ctx = _accountsSectionKey.currentContext;
                                    if (ctx != null) {
                                      Scrollable.ensureVisible(
                                        ctx,
                                        duration: const Duration(milliseconds: 380),
                                        curve: Curves.easeOutCubic,
                                      );
                                    }
                                  }
                                },
                              ),
                              const SizedBox(height: 20),
                              _buildActionStrip(context),
                              const SizedBox(height: 24),
                              _buildComingUpSection(context),
                              const SizedBox(height: 28),
                              KeyedSubtree(
                                key: _accountsSectionKey,
                                child: _buildAccountsStrip(context),
                              ),
                              const SizedBox(height: 28),
                              _buildRecentTransactionsSection(context),
                            ],
                          ),
                        const SizedBox(height: 60),
                      ],
                    ),
                  ),
                ),
              ),
            ),

            // Floating Back-to-Top Button (only rebuilds when threshold flips)
            Positioned(
              right: 18,
              bottom: 88,
              child: BluppBackToTopButton(scrollController: _scrollController),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildHeader(BuildContext context) {
    final screenWidth = MediaQuery.of(context).size.width;
    final isCompact = screenWidth < 680;
    final walletLabels = ['All Wallets', 'Investment', 'Loans & Bills', 'Savings'];
    final activeWalletLabel = walletLabels[_selectedWalletTile % walletLabels.length];

    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        // Left circular brand / menu pill matching reference
        _headerCircleBtn(
          icon: Icons.workspaces_rounded,
          tooltip: 'Menu',
          iconColor: AppTheme.textPrimary,
          onTap: () => BluppMobileMenu.show(
            context,
            state: state,
            currentTabIndex: 0,
            onNavigateTab: onNavigateTab,
          ),
        ),
        // Center "All Wallets ↕" selector pill
        MouseRegion(
          cursor: SystemMouseCursors.click,
          child: GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: () => _showNetWorthFormulaSheet(context),
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 9),
              decoration: BoxDecoration(
                color: AppTheme.surface,
                borderRadius: BorderRadius.circular(999),
                border: Border.all(
                  color: AppTheme.surfaceBorder.withValues(alpha: 0.7),
                  width: 0.8,
                ),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    activeWalletLabel,
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 13.5,
                      fontWeight: FontWeight.w600,
                      letterSpacing: -0.2,
                    ),
                  ),
                  const SizedBox(width: 4),
                  Icon(
                    Icons.unfold_more_rounded,
                    size: 16,
                    color: AppTheme.textSecondary,
                  ),
                ],
              ),
            ),
          ),
        ),
        // Right circular AI Advisor cat avatar -> opens AI Advisor (FomoScreen)
        Tooltip(
          message: 'AI Advisor',
          child: MouseRegion(
            cursor: SystemMouseCursors.click,
            child: GestureDetector(
              onTap: () => Navigator.of(context).push(
                MaterialPageRoute(builder: (_) => FomoScreen(state: state)),
              ),
              child: Container(
                width: isCompact ? 42 : 44,
                height: isCompact ? 42 : 44,
                decoration: const BoxDecoration(
                  shape: BoxShape.circle,
                  color: Colors.white,
                ),
                child: ClipOval(
                  child: Transform.scale(
                    scale: 1.48,
                    child: Image.asset(
                      'assets/images/ai_advisor_cat.jpg',
                      fit: BoxFit.cover,
                    ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _headerCircleBtn({
    Key? key,
    required IconData icon,
    required VoidCallback onTap,
    String? tooltip,
    Color? iconColor,
  }) {
    final btn = MouseRegion(
      cursor: SystemMouseCursors.click,
      child: InkWell(
        key: key,
        onTap: onTap,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          width: 38,
          height: 38,
          decoration: BoxDecoration(
            color: AppTheme.surfaceLight,
            shape: BoxShape.circle,
          ),
          child: Icon(icon, color: iconColor ?? AppTheme.textSecondary, size: 18),
        ),
      ),
    );
    return tooltip != null ? Tooltip(message: tooltip, child: btn) : btn;
  }

  Future<void> _handleToggleNetWorth(BuildContext context) async {
    if (!state.isNetWorthHidden) {
      state.toggleNetWorthVisibility();
      return;
    }
    final ok = await UniversalFaceId.authenticate();
    if (!context.mounted) return;
    if (ok) {
      state.toggleNetWorthVisibility();
    } else {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('Face ID authentication required to view Net Worth'),
          backgroundColor: AppTheme.surfaceElevated,
          behavior: SnackBarBehavior.floating,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        ),
      );
    }
  }

  // 1. TOTAL NET WORTH — open-canvas iOS hero
  Widget _buildNetWorthHeroCard(BuildContext context) {
    if (state.isRefreshing) {
      return BluppSkeleton.netWorthHero();
    }

    final netWorth = state.totalNetWorth;
    final totalBanks = state.totalBankBalance;
    final spendingBalance = state.spendingBalanceLeft;
    final investments = state.totalInvestmentsAndSavings;
    final totalLoans = state.totalLoans;

    final income = state.totalIncomeThisMonth;
    final expense = state.totalExpensesThisMonth;
    final growthPct = income > 0 ? ((income - expense) / income * 100) : 0.0;
    final isPositive = growthPct >= 0;

    return Container(
      padding: const EdgeInsets.all(20),
      decoration: BoxDecoration(
        color: AppTheme.surface,
        borderRadius: BorderRadius.circular(24),
        border: Border.all(
          color: AppTheme.surfaceBorder.withValues(alpha: 0.7),
          width: 0.8,
        ),
        boxShadow: [
          BoxShadow(
            color: Colors.black.withValues(alpha: AppTheme.isDark ? 0.28 : 0.05),
            blurRadius: 18,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                "Net Worth",
                style: TextStyle(
                  color: AppTheme.textMuted,
                  fontSize: 13.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
            const SizedBox(width: 6),
            InkWell(
              onTap: () => _handleToggleNetWorth(context),
              borderRadius: BorderRadius.circular(999),
              child: Padding(
                padding: const EdgeInsets.all(4),
                child: Icon(
                  state.isNetWorthHidden ? Icons.visibility_off_outlined : Icons.visibility_outlined,
                  color: AppTheme.textMuted,
                  size: 16,
                ),
              ),
            ),
          ],
        ),
        const SizedBox(height: 4),
        Row(
          crossAxisAlignment: CrossAxisAlignment.center,
          children: [
            Expanded(
              child: GestureDetector(
                behavior: HitTestBehavior.opaque,
                onTap: () => _handleToggleNetWorth(context),
                child: state.isNetWorthHidden
                    ? Text(
                        "••••••••••",
                        style: AppTheme.numeric(size: 34).copyWith(letterSpacing: 3.0),
                      )
                    : TweenAnimationBuilder<double>(
                        tween: Tween<double>(end: netWorth),
                        duration: MediaQuery.disableAnimationsOf(context)
                            ? Duration.zero
                            : const Duration(milliseconds: 480),
                        curve: AppTheme.easeOut,
                        builder: (context, val, _) => BluppAmountText(
                          formatted: AppTheme.formatCurrency(val),
                          size: 34,
                        ),
                      ),
              ),
            ),
            const SizedBox(width: 10),
            Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Container(
                  width: 22,
                  height: 22,
                  decoration: BoxDecoration(
                    color: isPositive ? AppTheme.iosGreen : AppTheme.expenseCoral,
                    shape: BoxShape.circle,
                  ),
                  child: Icon(
                    isPositive ? Icons.north_east_rounded : Icons.south_east_rounded,
                    color: Colors.white,
                    size: 13,
                  ),
                ),
                const SizedBox(width: 6),
                Text(
                  "${isPositive ? '+' : ''}${growthPct.toStringAsFixed(1)}%",
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 14,
                    fontWeight: FontWeight.w600,
                    letterSpacing: -0.2,
                  ),
                ),
              ],
            ),
          ],
        ),
        const SizedBox(height: 16),
        // Clean open-canvas 4-stat breakdown with hairline dividers (no box-in-box)
        Row(
          children: [
            _buildAssetStat(
              "Banks",
              state.isNetWorthHidden ? "••••" : AppTheme.formatCurrency(totalBanks),
              AppTheme.textPrimary,
            ),
            _hairlineDivider(),
            _buildAssetStat(
              "Spending",
              state.isNetWorthHidden ? "••••" : AppTheme.formatCurrency(spendingBalance),
              AppTheme.textPrimary,
            ),
            _hairlineDivider(),
            _buildAssetStat(
              "Investments",
              state.isNetWorthHidden ? "••••" : AppTheme.formatCurrency(investments),
              AppTheme.textPrimary,
            ),
            _hairlineDivider(),
            _buildAssetStat(
              "Loans",
              state.isNetWorthHidden ? "••••" : "-${AppTheme.formatCurrency(totalLoans)}",
              AppTheme.expenseCoral,
            ),
          ],
        ),
      ],
      ),
    );
  }

  Widget _hairlineDivider() => Container(
        height: 24,
        width: 0.8,
        margin: const EdgeInsets.symmetric(horizontal: 10),
        color: AppTheme.surfaceBorder.withValues(alpha: 0.7),
      );

  Widget _buildAssetStat(String title, String value, Color color) {
    return Expanded(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            title,
            style: TextStyle(
              color: AppTheme.textMuted,
              fontSize: 10.5,
              fontWeight: FontWeight.w500,
            ),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
          const SizedBox(height: 3),
          FittedBox(
            fit: BoxFit.scaleDown,
            alignment: Alignment.centerLeft,
            child: Text(
              value,
              style: AppTheme.numeric(
                size: 12.5,
                weight: FontWeight.w600,
                color: color,
                letterSpacing: -0.2,
              ),
              maxLines: 1,
            ),
          ),
        ],
      ),
    );
  }

  // Quiet quick shortcuts. Primary add lives on navbar +.
  Widget _buildActionStrip(BuildContext context) {
    return Row(
      children: [
        Expanded(
          child: InkWell(
            onTap: () {
              showModalBottomSheet(
                context: context,
                isScrollControlled: true,
                backgroundColor: Colors.transparent,
                builder: (_) => AiReceiptScannerSheet(state: state),
              );
            },
            borderRadius: BorderRadius.circular(AppTheme.radiusPill),
            child: Container(
              height: 44,
              padding: const EdgeInsets.symmetric(horizontal: 14),
              decoration: BoxDecoration(
                color: AppTheme.surfaceLight,
                borderRadius: BorderRadius.circular(AppTheme.radiusPill),
                border: Border.all(color: AppTheme.surfaceBorder.withValues(alpha: 0.7), width: 0.8),
              ),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Icon(Icons.document_scanner_rounded, size: 17, color: AppTheme.textSecondary),
                  const SizedBox(width: 8),
                  Text(
                    'Scan receipt',
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 13,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
        const SizedBox(width: 10),
        Expanded(
          child: InkWell(
            onTap: () => Navigator.of(context).push(
              MaterialPageRoute(builder: (_) => FomoScreen(state: state)),
            ),
            borderRadius: BorderRadius.circular(AppTheme.radiusPill),
            child: Container(
              height: 44,
              padding: const EdgeInsets.symmetric(horizontal: 14),
              decoration: BoxDecoration(
                color: AppTheme.surfaceLight,
                borderRadius: BorderRadius.circular(AppTheme.radiusPill),
                border: Border.all(color: AppTheme.surfaceBorder.withValues(alpha: 0.7), width: 0.8),
              ),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Icon(Icons.psychology_alt_rounded, size: 17, color: AppTheme.textSecondary),
                  const SizedBox(width: 8),
                  Text(
                    'Spending check',
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 13,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }

  // Upcoming bills and plans, with one clear entry to the full Plan screen.
  Widget _buildComingUpSection(BuildContext context) {
    final now = DateTime.now();
    final endOfWeek = now.add(const Duration(days: 7));
    final plans = state.plannedExpenses
        .where((p) => !p.date.isBefore(DateTime(now.year, now.month, now.day)) && p.date.isBefore(endOfWeek))
        .toList()
      ..sort((a, b) => a.date.compareTo(b.date));
    final upcoming = plans.take(3).toList();
    final total = plans.fold<double>(0, (sum, p) => sum + p.amount);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Text(
              'Coming up',
              style: TextStyle(
                color: AppTheme.textPrimary,
                fontSize: 16,
                fontWeight: FontWeight.w600,
              ),
            ),
            const Spacer(),
            TextButton(
              onPressed: () => Navigator.of(context).push(
                MaterialPageRoute(builder: (_) => CalendarScreen(state: state)),
              ),
              style: TextButton.styleFrom(
                foregroundColor: AppTheme.accentInk,
                padding: const EdgeInsets.symmetric(horizontal: 8),
                minimumSize: const Size(0, 32),
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              ),
              child: const Text('Open plan', style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600)),
            ),
          ],
        ),
        const SizedBox(height: 6),
        if (upcoming.isEmpty)
          Container(
            width: double.infinity,
            padding: const EdgeInsets.all(16),
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            child: Row(
              children: [
                Container(
                  width: 38,
                  height: 38,
                  decoration: BoxDecoration(
                    color: AppTheme.accentTint,
                    shape: BoxShape.circle,
                  ),
                  child: Icon(Icons.event_available_rounded, color: AppTheme.accentInk, size: 19),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Nothing due this week',
                        style: TextStyle(color: AppTheme.textPrimary, fontSize: 13.5, fontWeight: FontWeight.w600),
                      ),
                      const SizedBox(height: 2),
                      Text(
                        'Plan a bill or a purchase before it happens.',
                        style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5),
                      ),
                    ],
                  ),
                ),
                Icon(Icons.chevron_right_rounded, color: AppTheme.textMuted, size: 20),
              ],
            ),
          )
        else
          Container(
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            clipBehavior: Clip.antiAlias,
            child: Column(
              children: [
                for (var i = 0; i < upcoming.length; i++) ...[
                  InkWell(
                    onTap: () => Navigator.of(context).push(
                      MaterialPageRoute(builder: (_) => CalendarScreen(state: state)),
                    ),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
                      child: Row(
                        children: [
                          Container(
                            width: 38,
                            height: 38,
                            decoration: BoxDecoration(
                              color: AppTheme.warningAmber.withValues(alpha: 0.14),
                              shape: BoxShape.circle,
                            ),
                            child: Icon(
                              Icons.event_outlined,
                              color: AppTheme.warningAmber,
                              size: 18,
                            ),
                          ),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  upcoming[i].title,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: TextStyle(
                                    color: AppTheme.textPrimary,
                                    fontSize: 13.5,
                                    fontWeight: FontWeight.w600,
                                  ),
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  '${upcoming[i].date.day}/${upcoming[i].date.month} • ${upcoming[i].isRecurring ? 'Recurring' : 'One-off'}',
                                  style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5),
                                ),
                              ],
                            ),
                          ),
                          Text(
                            AppTheme.formatCurrency(upcoming[i].amount),
                            style: AppTheme.numeric(size: 13, weight: FontWeight.w600, letterSpacing: -0.2),
                          ),
                        ],
                      ),
                    ),
                  ),
                  if (i < upcoming.length - 1)
                    Divider(
                      height: 0.6,
                      indent: 66,
                      endIndent: 16,
                      color: AppTheme.surfaceBorder.withValues(alpha: 0.6),
                    ),
                ],
                if (plans.length > upcoming.length)
                  Padding(
                    padding: const EdgeInsets.fromLTRB(16, 4, 16, 10),
                    child: Row(
                      children: [
                        Text(
                          '+${plans.length - upcoming.length} more this week',
                          style: TextStyle(color: AppTheme.textMuted, fontSize: 11),
                        ),
                        const Spacer(),
                        Text(
                          AppTheme.formatCurrency(total),
                          style: TextStyle(color: AppTheme.textMuted, fontSize: 11, fontWeight: FontWeight.w600),
                        ),
                      ],
                    ),
                  ),
              ],
            ),
          ),
      ],
    );
  }

  // Compact account overview. Management lives on a dedicated screen.
  Widget _buildAccountsStrip(BuildContext context) {
    final banks = state.bankAccounts;
    final total = state.totalBankBalance;
    final investments = state.totalInvestmentsAndSavings;
    final loans = state.totalLoans;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Text(
              'Accounts',
              style: TextStyle(
                color: AppTheme.textPrimary,
                fontSize: 16,
                fontWeight: FontWeight.w600,
              ),
            ),
            const Spacer(),
            TextButton(
              onPressed: () => _openWallet(context),
              style: TextButton.styleFrom(
                foregroundColor: AppTheme.accentInk,
                padding: const EdgeInsets.symmetric(horizontal: 8),
                minimumSize: const Size(0, 32),
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              ),
              child: const Text('Manage', style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600)),
            ),
          ],
        ),
        const SizedBox(height: 6),
        InkWell(
          onTap: () => _openWallet(context),
          borderRadius: BorderRadius.circular(AppTheme.radiusLg),
          child: Container(
            padding: const EdgeInsets.all(16),
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            child: Column(
              children: [
                Row(
                  children: [
                    Container(
                      width: 42,
                      height: 42,
                      decoration: BoxDecoration(
                        color: AppTheme.accentTint,
                        shape: BoxShape.circle,
                      ),
                      child: Icon(Icons.account_balance_wallet_rounded, color: AppTheme.accentInk, size: 20),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'In banks',
                            style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5),
                          ),
                          const SizedBox(height: 2),
                          Text(
                            AppTheme.formatCurrency(total),
                            style: AppTheme.numeric(size: 19, weight: FontWeight.w700, letterSpacing: -0.5),
                          ),
                        ],
                      ),
                    ),
                    Icon(Icons.chevron_right_rounded, color: AppTheme.textMuted, size: 20),
                  ],
                ),
                const SizedBox(height: 14),
                Row(
                  children: [
                    Expanded(
                      child: _buildAccountMiniStat(
                        '${banks.length} ${banks.length == 1 ? 'bank' : 'banks'}',
                        'Linked',
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: _buildAccountMiniStat(
                        AppTheme.formatCurrency(investments),
                        'Investments',
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: _buildAccountMiniStat(
                        '-${AppTheme.formatCurrency(loans)}',
                        'Loans',
                        color: loans > 0 ? AppTheme.expenseCoral : AppTheme.textMuted,
                      ),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildAccountMiniStat(String value, String label, {Color? color}) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        FittedBox(
          fit: BoxFit.scaleDown,
          alignment: Alignment.centerLeft,
          child: Text(
            value,
            maxLines: 1,
            style: AppTheme.numeric(
              size: 12.5,
              weight: FontWeight.w600,
              letterSpacing: -0.2,
              color: color ?? AppTheme.textPrimary,
            ),
          ),
        ),
        const SizedBox(height: 2),
        Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: AppTheme.textMuted, fontSize: 10.5),
        ),
      ],
    );
  }

  void _openWallet(BuildContext context) {
    Navigator.of(context).push(
      MaterialPageRoute(
        builder: (walletContext) => Scaffold(
          backgroundColor: AppTheme.background,
          appBar: AppBar(
            backgroundColor: AppTheme.background,
            elevation: 0,
            surfaceTintColor: Colors.transparent,
            title: Text(
              'Wallet',
              style: TextStyle(
                color: AppTheme.textPrimary,
                fontSize: 24,
                fontWeight: FontWeight.w700,
                letterSpacing: -0.8,
              ),
            ),
          ),
          body: ListenableBuilder(
            listenable: state,
            builder: (context, _) => SingleChildScrollView(
              padding: EdgeInsets.fromLTRB(
                20,
                8,
                20,
                32 + MediaQuery.paddingOf(context).bottom,
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  _buildBankAccountsSection(context),
                  const SizedBox(height: 28),
                  _buildInvestmentsSection(context),
                  const SizedBox(height: 28),
                  _buildLoansSection(context),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  // 2. ALL BANK ACCOUNTS SECTION
  Widget _buildBankAccountsSection(BuildContext context) {
    final totalBank = state.totalBankBalance;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  "Bank Accounts",
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 16,
                    fontWeight: FontWeight.w500,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  "Total in Banks: ${AppTheme.formatCurrency(totalBank)}",
                  style: TextStyle(color: AppTheme.primaryTeal,
                    fontSize: 12,
                    fontWeight: FontWeight.w500,
                  ),
                ),
              ],
            ),
            IconButton(
              icon: Icon(Icons.add_circle, color: AppTheme.primaryTeal),
              tooltip: "Add Bank Account",
              onPressed: () => _showAddBankDialog(context),
            ),
          ],
        ),
        const SizedBox(height: 14),

        if (state.isRefreshing)
          BluppSkeleton.bankCardsList()
        else
          RepaintBoundary(
            child: BluppBankWallet(
              state: state,
              onManageBank: (bank) => _showManageBankSheet(context, bank),
              onAddMoney: (bank) => _showAddMoneyDialog(context, bank),
              onMinusMoney: (bank) => _showMinusBankMoneyDialog(context, bank),
              onAddNewCard: () => _showAddBankDialog(context),
            ),
          ),
      ],
    );
  }





  // 3. INVESTMENTS & SAVINGS (ASNB, etc.)
  Widget _buildInvestmentsSection(BuildContext context) {
    final totalInvestments = state.totalInvestmentsAndSavings;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  "Investments & Savings",
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 16,
                    fontWeight: FontWeight.w500,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  "Portfolio Total: ${AppTheme.formatCurrency(totalInvestments)}",
                  style: TextStyle(color: AppTheme.textSecondary,
                    fontSize: 12,
                    fontWeight: FontWeight.w500,
                  ),
                ),
              ],
            ),
            IconButton(
              icon: Icon(Icons.add_circle, color: AppTheme.textSecondary),
              tooltip: "Add Investment or Savings",
              onPressed: () => _showAddInvestmentDialog(context),
            ),
          ],
        ),
        const SizedBox(height: 12),
        if (state.investments.isEmpty)
          BluppEmptyState(
            icon: Icons.savings_outlined,
            title: "No investments or savings",
            description: "Track your ASNB, Tabung Haji, stocks, or emergency savings here.",
            actionLabel: "Add Asset",
            onAction: () => _showAddInvestmentDialog(context),
          )
        else
          Container(
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            clipBehavior: Clip.antiAlias,
            child: Column(
              children: List.generate(state.investments.length, (index) {
                final inv = state.investments[index];
                return Column(
                  children: [
                    InkWell(
                      onTap: () => _showManageInvestmentSheet(context, inv),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                        child: Row(
                          children: [
                            Container(
                              width: 40,
                              height: 40,
                              decoration: BoxDecoration(
                                color: inv.color.withValues(alpha: 0.14),
                                shape: BoxShape.circle,
                              ),
                              child: Icon(inv.icon, color: inv.color, size: 19),
                            ),
                            const SizedBox(width: 12),
                            Expanded(
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    inv.name,
                                    style: TextStyle(
                                      color: AppTheme.textPrimary,
                                      fontSize: 14,
                                      fontWeight: FontWeight.w600,
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                  const SizedBox(height: 2),
                                  Text(
                                    "${inv.institution} · +${inv.returnRateAnnual}% p.a.",
                                    style: TextStyle(
                                      color: AppTheme.textMuted,
                                      fontSize: 11.5,
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                ],
                              ),
                            ),
                            const SizedBox(width: 8),
                            Column(
                              crossAxisAlignment: CrossAxisAlignment.end,
                              children: [
                                Text(
                                  AppTheme.formatCurrency(inv.balance),
                                  style: AppTheme.numeric(size: 14, weight: FontWeight.w600, letterSpacing: -0.2),
                                ),
                                const SizedBox(height: 6),
                                Row(
                                  mainAxisSize: MainAxisSize.min,
                                  children: [
                                    InkWell(
                                      onTap: () => _showMinusInvestmentDialog(context, inv),
                                      borderRadius: BorderRadius.circular(999),
                                      child: Container(
                                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                                        decoration: BoxDecoration(
                                          color: AppTheme.surfaceLight,
                                          borderRadius: BorderRadius.circular(999),
                                        ),
                                        child: Text(
                                          "Minus",
                                          style: TextStyle(
                                            color: AppTheme.textSecondary,
                                            fontSize: 10.5,
                                            fontWeight: FontWeight.w600,
                                          ),
                                        ),
                                      ),
                                    ),
                                    const SizedBox(width: 6),
                                    InkWell(
                                      onTap: () => _confirmDeleteInvestment(context, inv),
                                      borderRadius: BorderRadius.circular(999),
                                      child: Padding(
                                        padding: const EdgeInsets.all(4),
                                        child: Icon(
                                          Icons.delete_outline_rounded,
                                          size: 15,
                                          color: AppTheme.textMuted,
                                        ),
                                      ),
                                    ),
                                  ],
                                ),
                              ],
                            ),
                          ],
                        ),
                      ),
                    ),
                    if (index < state.investments.length - 1)
                      Divider(
                        height: 0.6,
                        indent: 68,
                        endIndent: 16,
                        color: AppTheme.surfaceBorder.withValues(alpha: 0.6),
                      ),
                  ],
                );
              }),
            ),
          ),
      ],
    );
  }

  // 4. LOANS & LIABILITIES
  Widget _buildLoansSection(BuildContext context) {
    final totalLoans = state.totalLoans;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  "Loans & Liabilities",
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 16,
                    fontWeight: FontWeight.w500,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  "Deducted from Net Worth: -${AppTheme.formatCurrency(totalLoans)}",
                  style: TextStyle(color: AppTheme.expenseCoral,
                    fontSize: 12,
                    fontWeight: FontWeight.w500,
                  ),
                ),
              ],
            ),
            IconButton(
              icon: Icon(Icons.add_circle, color: AppTheme.expenseCoral),
              tooltip: "Add Loan or Commitment",
              onPressed: () => _showAddLoanDialog(context),
            ),
          ],
        ),
        const SizedBox(height: 12),
        if (state.loans.isEmpty)
          BluppEmptyState(
            icon: Icons.check_circle_outline,
            title: "Debt-free status",
            description: "You currently have no recorded loans or liabilities.",
            actionLabel: "Add Liability",
            onAction: () => _showAddLoanDialog(context),
          )
        else
          Container(
            decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
            clipBehavior: Clip.antiAlias,
            child: Column(
              children: List.generate(state.loans.length, (index) {
                final loan = state.loans[index];
                return Column(
                  children: [
                    InkWell(
                      onTap: () => _showManageLoanSheet(context, loan),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                        child: Row(
                          children: [
                            Container(
                              width: 40,
                              height: 40,
                              decoration: BoxDecoration(
                                color: loan.color.withValues(alpha: 0.14),
                                shape: BoxShape.circle,
                              ),
                              child: Icon(loan.icon, color: loan.color, size: 19),
                            ),
                            const SizedBox(width: 12),
                            Expanded(
                              child: Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    loan.name,
                                    style: TextStyle(
                                      color: AppTheme.textPrimary,
                                      fontSize: 14,
                                      fontWeight: FontWeight.w600,
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                  const SizedBox(height: 2),
                                  Text(
                                    "Due ${loan.dueDayOfMonth}th · ${AppTheme.formatCurrency(loan.monthlyInstallment)}/mo",
                                    style: TextStyle(
                                      color: AppTheme.textMuted,
                                      fontSize: 11.5,
                                    ),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                ],
                              ),
                            ),
                            const SizedBox(width: 8),
                            Column(
                              crossAxisAlignment: CrossAxisAlignment.end,
                              children: [
                                Text(
                                  AppTheme.formatCurrency(loan.remainingBalance),
                                  style: AppTheme.numeric(
                                    size: 14,
                                    weight: FontWeight.w600,
                                    color: AppTheme.expenseCoral,
                                    letterSpacing: -0.2,
                                  ),
                                ),
                                const SizedBox(height: 6),
                                Row(
                                  mainAxisSize: MainAxisSize.min,
                                  children: [
                                    InkWell(
                                      onTap: () => _showMinusLoanDialog(context, loan),
                                      borderRadius: BorderRadius.circular(999),
                                      child: Container(
                                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
                                        decoration: BoxDecoration(
                                          color: AppTheme.surfaceLight,
                                          borderRadius: BorderRadius.circular(999),
                                        ),
                                        child: Text(
                                          "Minus",
                                          style: TextStyle(
                                            color: AppTheme.textSecondary,
                                            fontSize: 10.5,
                                            fontWeight: FontWeight.w600,
                                          ),
                                        ),
                                      ),
                                    ),
                                    const SizedBox(width: 6),
                                    InkWell(
                                      onTap: () => _confirmDeleteLoan(context, loan),
                                      borderRadius: BorderRadius.circular(999),
                                      child: Padding(
                                        padding: const EdgeInsets.all(4),
                                        child: Icon(
                                          Icons.delete_outline_rounded,
                                          size: 15,
                                          color: AppTheme.textMuted,
                                        ),
                                      ),
                                    ),
                                  ],
                                ),
                              ],
                            ),
                          ],
                        ),
                      ),
                    ),
                    if (index < state.loans.length - 1)
                      Divider(
                        height: 0.6,
                        indent: 68,
                        endIndent: 16,
                        color: AppTheme.surfaceBorder.withValues(alpha: 0.6),
                      ),
                  ],
                );
              }),
            ),
          ),
      ],
    );
  }

  // Recent transactions preview
  Widget _buildRecentTransactionsSection(BuildContext context) {
    final recent = state.transactions.take(4).toList();

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(
              "Latest Transactions",
              style: TextStyle(
                color: AppTheme.textPrimary,
                fontSize: 16,
                fontWeight: FontWeight.w600,
              ),
            ),
            TextButton(
              onPressed: () => onNavigateTab(1),
              style: TextButton.styleFrom(
                foregroundColor: AppTheme.accentInk,
                padding: const EdgeInsets.symmetric(horizontal: 8),
                minimumSize: const Size(0, 32),
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              ),
              child: const Text(
                "View all",
                style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600),
              ),
            ),
          ],
        ),
        const SizedBox(height: 12),
        Container(
          decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
          clipBehavior: Clip.antiAlias,
          child: Column(
            children: List.generate(recent.length, (index) {
              final tx = recent[index];
              final category = state.getCategoryById(tx.categoryId);
              final isExpense = tx.type == TransactionType.expense;
              final isTransfer = tx.isTransfer || state.isTransferOrTopUp(tx);

              return Column(
                children: [
                  InkWell(
                    onTap: () => AddTransactionModal.show(context, state: state, existingTx: tx),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
                      child: Row(
                        children: [
                          Container(
                            width: 40,
                            height: 40,
                            decoration: BoxDecoration(
                              color: category.color.withValues(alpha: 0.14),
                              shape: BoxShape.circle,
                            ),
                            child: Icon(category.icon, color: category.color, size: 18),
                          ),
                          const SizedBox(width: 12),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  tx.title,
                                  style: TextStyle(
                                    color: AppTheme.textPrimary,
                                    fontSize: 14,
                                    fontWeight: FontWeight.w600,
                                  ),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  category.name,
                                  style: TextStyle(
                                    color: AppTheme.textMuted,
                                    fontSize: 11.5,
                                  ),
                                ),
                              ],
                            ),
                          ),
                          Text(
                            isTransfer
                                ? "⇄ ${AppTheme.formatCurrency(tx.amount)}"
                                : "${isExpense ? '-' : '+'}${AppTheme.formatCurrency(tx.amount)}",
                            style: AppTheme.numeric(
                              size: 14,
                              weight: FontWeight.w600,
                              letterSpacing: -0.2,
                              color: isTransfer
                                  ? AppTheme.accentLavender
                                  : (isExpense ? AppTheme.textPrimary : AppTheme.accentInk),
                            ),
                          ),
                          const SizedBox(width: 8),
                          InkWell(
                            onTap: () => _confirmDeleteTransaction(context, tx),
                            borderRadius: BorderRadius.circular(999),
                            child: Padding(
                              padding: const EdgeInsets.all(4),
                              child: Icon(
                                Icons.delete_outline_rounded,
                                size: 15,
                                color: AppTheme.textMuted,
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                  if (index < recent.length - 1)
                    Divider(
                      height: 0.6,
                      indent: 68,
                      endIndent: 16,
                      color: AppTheme.surfaceBorder.withValues(alpha: 0.6),
                    ),
                ],
              );
            }),
          ),
        ),
      ],
    );
  }

  void _confirmDeleteTransaction(BuildContext context, TransactionItem tx) {
    final isExpense = tx.type == TransactionType.expense;
    final bank = state.getBankById(tx.bankAccountId);
    final bankName = bank?.name ?? 'Bank Account';

    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.surface,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
          side: BorderSide(color: AppTheme.expenseCoral.withValues(alpha: 0.4)),
        ),
        title: Row(
          children: [
            Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: AppTheme.expenseCoral.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(10),
              ),
              child: Icon(Icons.delete_forever_rounded, color: AppTheme.expenseCoral, size: 22),
            ),
            const SizedBox(width: 12),
            Text(
              isExpense ? "Delete Expense" : "Delete Income",
              style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 18),
            ),
          ],
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              "Are you sure you want to delete '${tx.title}'?",
              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
            ),
            const SizedBox(height: 8),
            Text(
              "Amount: ${AppTheme.formatCurrency(tx.amount)}\n${isExpense ? 'This will restore ${AppTheme.formatCurrency(tx.amount)} back to $bankName and increase your spending balance.' : 'This will deduct ${AppTheme.formatCurrency(tx.amount)} from $bankName.'}\nYour net worth and Supabase cloud records will update automatically.",
              style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, height: 1.4),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
          ),
          ElevatedButton(
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.expenseCoral,
              foregroundColor: Colors.white,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
            ),
            onPressed: () {
              Navigator.pop(ctx);
              state.deleteTransaction(tx.id);
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(
                  backgroundColor: AppTheme.surfaceLight,
                  behavior: SnackBarBehavior.floating,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  content: Row(
                    children: [
                      Icon(Icons.check_circle_rounded, color: AppTheme.expenseCoral, size: 18),
                      const SizedBox(width: 8),
                      Text(
                        "Deleted '${tx.title}' (${isExpense ? 'Expense' : 'Income'})",
                        style: TextStyle(color: AppTheme.expenseCoral, fontWeight: FontWeight.w500),
                      ),
                    ],
                  ),
                ),
              );
            },
            child: const Text("Delete", style: TextStyle(fontWeight: FontWeight.w500)),
          ),
        ],
      ),
    );
  }

  // Formula Breakdown Bottom Sheet
  void _showNetWorthFormulaSheet(BuildContext context) {
    showModalBottomSheet(
      context: context,
      backgroundColor: AppTheme.surface,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(24)),
      ),
      builder: (context) {
        return Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    "Net Worth Formula",
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 16,
                      fontWeight: FontWeight.w500,
                    ),
                  ),
                  IconButton(
                    icon: Icon(Icons.close, color: AppTheme.textMuted),
                    onPressed: () => Navigator.pop(context),
                  ),
                ],
              ),
              const SizedBox(height: 12),
              Text(
                "Total Net Worth is dynamically synchronized across your bank balances, investments, and liabilities:",
                style: TextStyle(color: AppTheme.textSecondary, fontSize: 13, height: 1.4),
              ),
              const SizedBox(height: 16),
              _buildFormulaRow("All Banks Balance", "+ ${AppTheme.formatCurrency(state.totalBankBalance)}", AppTheme.textSecondary),
              _buildFormulaRow("Investments & ASNB", "+ ${AppTheme.formatCurrency(state.totalInvestmentsAndSavings)}", AppTheme.textSecondary),
              _buildFormulaRow("Loans & Liabilities", "- ${AppTheme.formatCurrency(state.totalLoans)}", AppTheme.expenseCoral),
              Divider(color: AppTheme.surfaceBorder, height: 24),
              _buildFormulaRow("TOTAL NET WORTH", AppTheme.formatCurrency(state.totalNetWorth), AppTheme.textPrimary, isBold: true),
              const SizedBox(height: 16),
            ],
          ),
        );
      },
    );
  }

  Widget _buildFormulaRow(String label, String value, Color color, {bool isBold = false}) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(
            label,
            style: TextStyle(
              color: isBold ? AppTheme.textPrimary : AppTheme.textSecondary,
              fontSize: isBold ? 14 : 12,
              fontWeight: isBold ? FontWeight.w500 : FontWeight.w500,
            ),
          ),
          Text(
            value,
            style: TextStyle(
              color: color,
              fontSize: isBold ? 16 : 13,
              fontWeight: FontWeight.w500,
            ),
          ),
        ],
      ),
    );
  }

  // Dialog: Add Bank Account
  void _showAddBankDialog(BuildContext context) {
    final nameController = TextEditingController();
    final accController = TextEditingController();
    final balanceController = TextEditingController();
    String accountType = 'Savings';
    Color selectedColor = const Color(0xFF10B981);
    bool userManuallyPickedColor = false;
    String? nameError;
    String? balanceError;

    showDialog(
      context: context,
      builder: (context) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: selectedColor.withValues(alpha: 0.18),
                      borderRadius: BorderRadius.circular(8),
                    ),
                    child: Icon(Icons.account_balance_rounded, color: selectedColor, size: 18),
                  ),
                  const SizedBox(width: 10),
                  Text(
                    "Link Bank Account",
                    style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w600, fontSize: 17),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Horizontal Boxed Type Selector
                    Text("Account Type", style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w500)),
                    const SizedBox(height: 6),
                    BluppBoxedSegment<String>(
                      selectedValue: accountType,
                      items: const [
                        BluppSegmentItem(value: 'Savings', label: 'Savings', icon: Icons.account_balance_outlined),
                        BluppSegmentItem(value: 'Current', label: 'Current', icon: Icons.credit_card_outlined),
                        BluppSegmentItem(value: 'Wallet', label: 'E-Wallet', icon: Icons.phone_android_outlined),
                      ],
                      onSelected: (val) {
                        setDialogState(() {
                          accountType = val;
                          if (!userManuallyPickedColor) {
                            if (val == 'Wallet') {
                              selectedColor = const Color(0xFF0284C7);
                            } else {
                              selectedColor = BankAccount.guessColor(nameController.text.trim());
                            }
                          }
                        });
                      },
                    ),
                    const SizedBox(height: 14),

                    // Bank Name Field with Hint
                    TextField(
                      controller: nameController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 14),
                      decoration: InputDecoration(
                        labelText: "Bank / Institution Name",
                        hintText: "e.g. Maybank, CIMB, Bank Islam, RHB",
                        hintStyle: TextStyle(color: AppTheme.textMuted, fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary, fontSize: 12),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                      onChanged: (val) {
                        setDialogState(() {
                          if (nameError != null) nameError = null;
                          if (!userManuallyPickedColor && val.trim().isNotEmpty) {
                            selectedColor = BankAccount.guessColor(val);
                          }
                        });
                      },
                    ),
                    BluppFieldError(fieldName: "Bank Name", errorMessage: nameError),
                    const SizedBox(height: 12),

                    // Account Number with Hint
                    TextField(
                      controller: accController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 14),
                      decoration: InputDecoration(
                        labelText: "Account Number (Masked or Partial)",
                        hintText: "e.g. •••• 1234 or 5140 1234 5678",
                        hintStyle: TextStyle(color: AppTheme.textMuted, fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary, fontSize: 12),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),

                    // Balance with Hint
                    TextField(
                      controller: balanceController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 14),
                      decoration: InputDecoration(
                        labelText: "Current Balance (${state.baseCurrency})",
                        hintText: "e.g. 2,500.00",
                        hintStyle: TextStyle(color: AppTheme.textMuted, fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary, fontSize: 12),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                      onChanged: (_) {
                        if (balanceError != null) setDialogState(() => balanceError = null);
                      },
                    ),
                    BluppFieldError(fieldName: "Starting Balance", errorMessage: balanceError),
                    const SizedBox(height: 14),

                    // Card Colour Palette
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text("Card & Theme Colour", style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w500)),
                        Container(
                          width: 14,
                          height: 14,
                          decoration: BoxDecoration(color: selectedColor, shape: BoxShape.circle),
                        ),
                      ],
                    ),
                    const SizedBox(height: 8),
                    Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: BankAccount.colorPresets.map((preset) {
                        final c = preset['color'] as Color;
                        final isSelected = selectedColor.toARGB32() == c.toARGB32();
                        return GestureDetector(
                          onTap: () {
                            setDialogState(() {
                              selectedColor = c;
                              userManuallyPickedColor = true;
                            });
                          },
                          child: Container(
                            width: 32,
                            height: 32,
                            decoration: BoxDecoration(
                              color: c,
                              shape: BoxShape.circle,
                              border: Border.all(
                                color: isSelected ? Colors.white : Colors.transparent,
                                width: 2.5,
                              ),
                              boxShadow: isSelected
                                  ? [
                                      BoxShadow(
                                        color: c.withValues(alpha: 0.6),
                                        blurRadius: 8,
                                        spreadRadius: 1,
                                      )
                                    ]
                                  : null,
                            ),
                            child: isSelected
                                ? const Icon(Icons.check, size: 16, color: Colors.white)
                                : null,
                          ),
                        );
                      }).toList(),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(context),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: selectedColor,
                    foregroundColor: Colors.white,
                    elevation: 0,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                  ),
                  onPressed: () {
                    final name = nameController.text.trim();
                    final acc = accController.text.trim();
                    final balanceText = balanceController.text.trim().replaceAll(',', '');
                    final balance = double.tryParse(balanceText);

                    bool hasError = false;
                    if (name.isEmpty) {
                      setDialogState(() => nameError = "Where: Bank Name • Why: Name is required to track this account");
                      hasError = true;
                    }
                    if (balance == null) {
                      setDialogState(() => balanceError = "Where: Starting Balance • Why: Enter a valid numeric amount (e.g. 1500.00)");
                      hasError = true;
                    }

                    if (!hasError) {
                      state.addBankAccount(
                        name,
                        acc.isEmpty ? '•••• 0000' : acc,
                        balance!,
                        selectedColor,
                      );
                      Navigator.pop(context);
                    }
                  },
                  child: const Text("Add Account", style: TextStyle(fontWeight: FontWeight.w600, fontSize: 13)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // Dialog: Minus / Withdraw Money from Bank Account
  void _showMinusBankMoneyDialog(BuildContext context, BankAccount bank) {
    final amountController = TextEditingController();
    final noteController = TextEditingController(text: 'Withdrawal from ${bank.name}');

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            final double currentAmount = double.tryParse(amountController.text.trim()) ?? 0.0;
            final double remainingBalance = (bank.balance - currentAmount).clamp(0.0, double.infinity);

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(12),
                side: BorderSide(color: Colors.orange.withValues(alpha: 0.35)),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: Colors.orange.withValues(alpha: 0.18),
                      borderRadius: BorderRadius.circular(12),
                    ),
                    child: const Icon(Icons.remove_circle_outline_rounded, color: Colors.orangeAccent, size: 22),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          "Minus / Withdraw",
                          style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 18),
                        ),
                        Text(
                          "${bank.name} (${bank.accountNumber})",
                          style: const TextStyle(color: Colors.orangeAccent, fontSize: 13, fontWeight: FontWeight.w600),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Container(
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(color: AppTheme.surfaceBorder),
                      ),
                      child: Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text("Current Balance", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(bank.balance), style: TextStyle(color: bank.color, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                          const Icon(Icons.arrow_forward, color: Colors.grey, size: 16),
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: [
                              Text("After Minus", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(remainingBalance), style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Quick Chips
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        for (final chip in [
                          {"label": "+RM 50", "amt": 50.0},
                          {"label": "+RM 100", "amt": 100.0},
                          {"label": "+RM 500", "amt": 500.0},
                          {"label": "All", "amt": bank.balance},
                        ])
                          InkWell(
                            onTap: () {
                              setDialogState(() {
                                amountController.text = (chip["amt"] as double).toStringAsFixed(0);
                              });
                            },
                            borderRadius: BorderRadius.circular(8),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                              decoration: BoxDecoration(
                                color: Colors.orange.withValues(alpha: 0.12),
                                borderRadius: BorderRadius.circular(8),
                                border: Border.all(color: Colors.orange.withValues(alpha: 0.3)),
                              ),
                              child: Text(
                                chip["label"] as String,
                                style: const TextStyle(color: Colors.orangeAccent, fontSize: 11, fontWeight: FontWeight.w500),
                              ),
                            ),
                          ),
                      ],
                    ),
                    const SizedBox(height: 16),

                    TextField(
                      controller: amountController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      autofocus: true,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.bold),
                      onChanged: (_) => setDialogState(() {}),
                      decoration: InputDecoration(
                        labelText: "Amount to Deduct (RM)",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: const Icon(Icons.money_off_rounded, color: Colors.orangeAccent),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: noteController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 14),
                      decoration: InputDecoration(
                        labelText: "Note / Description",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.edit_note_rounded, color: AppTheme.textMuted),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(dialogCtx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Colors.orangeAccent,
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  ),
                  onPressed: () {
                    final amount = double.tryParse(amountController.text.trim()) ?? 0.0;
                    if (amount > 0) {
                      state.minusMoneyFromBank(
                        bank.id,
                        amount,
                        note: noteController.text.trim().isEmpty ? null : noteController.text.trim(),
                      );
                      Navigator.pop(dialogCtx);
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          backgroundColor: AppTheme.surfaceLight,
                          behavior: SnackBarBehavior.floating,
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                          content: Row(
                            children: [
                              const Icon(Icons.check_circle_rounded, color: Colors.orangeAccent, size: 18),
                              const SizedBox(width: 8),
                              Text(
                                "Withdrew ${AppTheme.formatCurrency(amount)} from ${bank.name}",
                                style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                              ),
                            ],
                          ),
                        ),
                      );
                    }
                  },
                  child: const Text("Confirm Minus", style: TextStyle(fontWeight: FontWeight.w500)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // Dialog: Add Money to Bank Account
  void _showAddMoneyDialog(BuildContext context, BankAccount bank) {
    final amountController = TextEditingController();
    final otherBanks = state.bankAccounts.where((b) => b.id != bank.id).toList();
    bool isTransferMode = false;
    String fromBankId = otherBanks.isNotEmpty ? otherBanks.first.id : '';
    final noteController = TextEditingController(text: 'Top up to ${bank.name}');

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (context, setDialogState) {
            void setQuickAmount(double amt) {
              setDialogState(() {
                amountController.text = amt.toStringAsFixed(0);
              });
            }

            final fromBank = otherBanks.isNotEmpty
                ? state.getBankById(fromBankId)
                : null;

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(16),
                side: BorderSide(
                  color: isTransferMode
                      ? const Color(0xFF38BDF8).withValues(alpha: 0.4)
                      : AppTheme.primaryTeal.withValues(alpha: 0.3),
                ),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: (isTransferMode ? const Color(0xFF38BDF8) : AppTheme.primaryTeal).withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(12),
                    ),
                    child: Icon(
                      isTransferMode ? Icons.swap_horiz_rounded : Icons.add_card_rounded,
                      color: isTransferMode ? const Color(0xFF38BDF8) : AppTheme.primaryTeal,
                      size: 22,
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          isTransferMode ? "Transfer To Bank" : "Add Money",
                          style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w700, fontSize: 17),
                        ),
                        Text(
                          bank.name,
                          style: TextStyle(
                            color: isTransferMode ? const Color(0xFF38BDF8) : AppTheme.primaryTeal,
                            fontSize: 13,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      "Target Bank Balance: ${AppTheme.formatCurrency(bank.balance)}",
                      style: TextStyle(color: AppTheme.textSecondary, fontSize: 12),
                    ),
                    const SizedBox(height: 12),

                    // Top up Mode Selector (if other banks exist)
                    if (otherBanks.isNotEmpty) ...[
                      Container(
                        padding: const EdgeInsets.all(4),
                        decoration: BoxDecoration(
                          color: AppTheme.surfaceLight,
                          borderRadius: BorderRadius.circular(10),
                          border: Border.all(color: AppTheme.surfaceBorder),
                        ),
                        child: Row(
                          children: [
                            Expanded(
                              child: InkWell(
                                onTap: () {
                                  setDialogState(() {
                                    isTransferMode = false;
                                    noteController.text = 'Top up to ${bank.name}';
                                  });
                                },
                                borderRadius: BorderRadius.circular(8),
                                child: Container(
                                  padding: const EdgeInsets.symmetric(vertical: 8),
                                  decoration: BoxDecoration(
                                    color: !isTransferMode ? AppTheme.primaryTeal : Colors.transparent,
                                    borderRadius: BorderRadius.circular(8),
                                  ),
                                  child: Text(
                                    "Direct Deposit",
                                    textAlign: TextAlign.center,
                                    style: TextStyle(
                                      color: !isTransferMode ? Colors.black : AppTheme.textMuted,
                                      fontWeight: !isTransferMode ? FontWeight.w700 : FontWeight.w500,
                                      fontSize: 11,
                                    ),
                                  ),
                                ),
                              ),
                            ),
                            Expanded(
                              child: InkWell(
                                onTap: () {
                                  setDialogState(() {
                                    isTransferMode = true;
                                    noteController.text = 'Top up from ${fromBank?.name ?? "another bank"}';
                                  });
                                },
                                borderRadius: BorderRadius.circular(8),
                                child: Container(
                                  padding: const EdgeInsets.symmetric(vertical: 8),
                                  decoration: BoxDecoration(
                                    color: isTransferMode ? const Color(0xFF38BDF8) : Colors.transparent,
                                    borderRadius: BorderRadius.circular(8),
                                  ),
                                  child: Text(
                                    "From Other Bank",
                                    textAlign: TextAlign.center,
                                    style: TextStyle(
                                      color: isTransferMode ? Colors.black : AppTheme.textMuted,
                                      fontWeight: isTransferMode ? FontWeight.w700 : FontWeight.w500,
                                      fontSize: 11,
                                    ),
                                  ),
                                ),
                              ),
                            ),
                          ],
                        ),
                      ),
                      const SizedBox(height: 12),
                    ],

                    // If Transfer Mode: Show Source Bank Dropdown and Helper Info
                    if (isTransferMode && fromBank != null) ...[
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                        decoration: BoxDecoration(
                          color: const Color(0xFF38BDF8).withValues(alpha: 0.1),
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(color: const Color(0xFF38BDF8).withValues(alpha: 0.25)),
                        ),
                        child: const Row(
                          children: [
                            Icon(Icons.shield_outlined, size: 14, color: Color(0xFF38BDF8)),
                            SizedBox(width: 6),
                            Expanded(
                              child: Text(
                                "Internal transfers do NOT count in your monthly living expenses.",
                                style: TextStyle(color: Color(0xFF38BDF8), fontSize: 11),
                              ),
                            ),
                          ],
                        ),
                      ),
                      const SizedBox(height: 10),
                      Text("Transfer From:", style: TextStyle(color: AppTheme.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
                      const SizedBox(height: 6),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 12),
                        decoration: BoxDecoration(
                          color: AppTheme.surfaceLight,
                          borderRadius: BorderRadius.circular(10),
                          border: Border.all(color: AppTheme.surfaceBorder),
                        ),
                        child: DropdownButtonHideUnderline(
                          child: DropdownButton<String>(
                            value: fromBankId,
                            isExpanded: true,
                            dropdownColor: AppTheme.surface,
                            style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                            items: otherBanks.map((b) {
                              return DropdownMenuItem(
                                value: b.id,
                                child: Text("${b.name} (${AppTheme.formatCurrency(b.balance)})"),
                              );
                            }).toList(),
                            onChanged: (val) {
                              if (val != null) {
                                setDialogState(() {
                                  fromBankId = val;
                                  noteController.text = 'Top up from ${state.getBankById(val)?.name ?? "bank"}';
                                });
                              }
                            },
                          ),
                        ),
                      ),
                      const SizedBox(height: 12),
                    ],

                    // Quick Chips
                    Wrap(
                      spacing: 8,
                      runSpacing: 6,
                      children: [50.0, 100.0, 200.0, 500.0, 1000.0].map((amt) {
                        return InkWell(
                          onTap: () => setQuickAmount(amt),
                          borderRadius: BorderRadius.circular(8),
                          child: Container(
                            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                            decoration: BoxDecoration(
                              color: AppTheme.surfaceLight,
                              borderRadius: BorderRadius.circular(8),
                              border: Border.all(color: AppTheme.surfaceBorder),
                            ),
                            child: Text(
                              "+RM ${amt.toInt()}",
                              style: TextStyle(
                                color: isTransferMode ? const Color(0xFF38BDF8) : AppTheme.primaryTeal,
                                fontSize: 11,
                                fontWeight: FontWeight.w600,
                              ),
                            ),
                          ),
                        );
                      }).toList(),
                    ),
                    const SizedBox(height: 14),

                    TextField(
                      controller: amountController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      autofocus: true,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.bold),
                      decoration: InputDecoration(
                        labelText: "Amount (RM)",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.payments_outlined, color: isTransferMode ? const Color(0xFF38BDF8) : AppTheme.primaryTeal),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: noteController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                      decoration: InputDecoration(
                        labelText: "Note / Description",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.edit_note_rounded, color: AppTheme.textMuted),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: isTransferMode ? const Color(0xFF38BDF8) : AppTheme.primaryTeal,
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  ),
                  onPressed: () {
                    final amount = double.tryParse(amountController.text.trim()) ?? 0.0;
                    if (amount > 0) {
                      if (isTransferMode && fromBank != null) {
                        if (fromBank.balance < amount) {
                          ScaffoldMessenger.of(context).showSnackBar(
                            SnackBar(
                              backgroundColor: AppTheme.expenseCoral,
                              content: Text("Insufficient funds in ${fromBank.name} (${AppTheme.formatCurrency(fromBank.balance)})"),
                            ),
                          );
                          return;
                        }
                        state.addMoneyToBank(
                          bank.id,
                          amount,
                          note: noteController.text.trim(),
                          fromBankId: fromBank.id,
                        );
                        Navigator.pop(ctx);
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(
                            backgroundColor: AppTheme.surfaceLight,
                            behavior: SnackBarBehavior.floating,
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                            content: Row(
                              children: [
                                const Icon(Icons.check_circle_rounded, color: Color(0xFF38BDF8), size: 18),
                                const SizedBox(width: 8),
                                Expanded(
                                  child: Text(
                                    "Transferred ${AppTheme.formatCurrency(amount)} from ${fromBank.name} to ${bank.name} (Exempt from Expenses)",
                                    style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                                  ),
                                ),
                              ],
                            ),
                          ),
                        );
                      } else {
                        state.addMoneyToBank(bank.id, amount, note: noteController.text.trim());
                        Navigator.pop(ctx);
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(
                            backgroundColor: AppTheme.surfaceLight,
                            behavior: SnackBarBehavior.floating,
                            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                            content: Row(
                              children: [
                                Icon(Icons.check_circle_rounded, color: AppTheme.primaryTeal, size: 18),
                                const SizedBox(width: 8),
                                Text(
                                  "Added ${AppTheme.formatCurrency(amount)} to ${bank.name}",
                                  style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                                ),
                              ],
                            ),
                          ),
                        );
                      }
                    }
                  },
                  child: Text(
                    isTransferMode ? "Confirm Transfer" : "Confirm Deposit",
                    style: const TextStyle(fontWeight: FontWeight.w700),
                  ),
                ),
              ],
            );
          },
        );
      },
    );
  }

  void _showTransferMoneyDialog(BuildContext context, [BankAccount? defaultFromBank]) {
    if (state.bankAccounts.length < 2) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          backgroundColor: AppTheme.surfaceLight,
          content: Text(
            "You need at least 2 bank accounts to transfer between them.",
            style: TextStyle(color: AppTheme.textPrimary),
          ),
        ),
      );
      return;
    }

    String fromBankId = defaultFromBank?.id ?? state.bankAccounts.first.id;
    String toBankId = state.bankAccounts.firstWhere((b) => b.id != fromBankId, orElse: () => state.bankAccounts.last).id;

    final amountController = TextEditingController();
    final noteController = TextEditingController(text: 'Transfer between accounts');

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            final fromBank = state.getBankById(fromBankId);
            final toBank = state.getBankById(toBankId);

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(16),
                side: BorderSide(color: const Color(0xFF38BDF8).withValues(alpha: 0.35)),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: const Color(0xFF38BDF8).withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: const Icon(Icons.swap_horiz_rounded, color: Color(0xFF38BDF8), size: 22),
                  ),
                  const SizedBox(width: 12),
                  Text(
                    "Transfer Between Banks",
                    style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w700, fontSize: 17),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                      decoration: BoxDecoration(
                        color: const Color(0xFF38BDF8).withValues(alpha: 0.08),
                        borderRadius: BorderRadius.circular(8),
                      ),
                      child: const Row(
                        children: [
                          Icon(Icons.info_outline_rounded, size: 14, color: Color(0xFF38BDF8)),
                          SizedBox(width: 6),
                          Expanded(
                            child: Text(
                              "Internal bank transfers reallocate money and are NOT counted as living expenses.",
                              style: TextStyle(color: Color(0xFF38BDF8), fontSize: 11),
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 14),

                    // From Bank
                    Text("From Source Bank:", style: TextStyle(color: AppTheme.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(color: AppTheme.surfaceLight, borderRadius: BorderRadius.circular(10)),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String>(
                          value: fromBankId,
                          isExpanded: true,
                          dropdownColor: AppTheme.surface,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                          items: state.bankAccounts.map((b) {
                            return DropdownMenuItem(
                              value: b.id,
                              child: Text("${b.name} (${AppTheme.formatCurrency(b.balance)})"),
                            );
                          }).toList(),
                          onChanged: (val) {
                            if (val != null) {
                              setDialogState(() {
                                fromBankId = val;
                                if (toBankId == fromBankId) {
                                  toBankId = state.bankAccounts.firstWhere((b) => b.id != fromBankId).id;
                                }
                              });
                            }
                          },
                        ),
                      ),
                    ),
                    const SizedBox(height: 12),

                    // To Bank
                    Text("To Destination Bank:", style: TextStyle(color: AppTheme.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(color: AppTheme.surfaceLight, borderRadius: BorderRadius.circular(10)),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String>(
                          value: toBankId,
                          isExpanded: true,
                          dropdownColor: AppTheme.surface,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                          items: state.bankAccounts.where((b) => b.id != fromBankId).map((b) {
                            return DropdownMenuItem(
                              value: b.id,
                              child: Text("${b.name} (${AppTheme.formatCurrency(b.balance)})"),
                            );
                          }).toList(),
                          onChanged: (val) {
                            if (val != null) {
                              setDialogState(() {
                                toBankId = val;
                              });
                            }
                          },
                        ),
                      ),
                    ),
                    const SizedBox(height: 14),

                    TextField(
                      controller: amountController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.bold),
                      decoration: InputDecoration(
                        labelText: "Transfer Amount (RM)",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: const Icon(Icons.payments_outlined, color: Color(0xFF38BDF8)),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),

                    TextField(
                      controller: noteController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                      decoration: InputDecoration(
                        labelText: "Note / Description",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.edit_note_rounded, color: AppTheme.textMuted),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: const Color(0xFF38BDF8),
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  ),
                  onPressed: () {
                    final amount = double.tryParse(amountController.text.trim()) ?? 0.0;
                    if (amount > 0 && fromBank != null && toBank != null) {
                      if (fromBank.balance < amount) {
                        ScaffoldMessenger.of(context).showSnackBar(
                          SnackBar(
                            backgroundColor: AppTheme.expenseCoral,
                            content: Text("Insufficient balance in ${fromBank.name} (${AppTheme.formatCurrency(fromBank.balance)})"),
                          ),
                        );
                        return;
                      }
                      state.transferBetweenBanks(
                        fromBankId: fromBank.id,
                        toBankId: toBank.id,
                        amount: amount,
                        note: noteController.text.trim(),
                      );
                      Navigator.pop(ctx);
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          backgroundColor: AppTheme.surfaceLight,
                          content: Row(
                            children: [
                              const Icon(Icons.check_circle_rounded, color: Color(0xFF38BDF8), size: 18),
                              const SizedBox(width: 8),
                              Text(
                                "Transferred ${AppTheme.formatCurrency(amount)} from ${fromBank.name} to ${toBank.name}",
                                style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                              ),
                            ],
                          ),
                        ),
                      );
                    }
                  },
                  child: const Text("Confirm Transfer", style: TextStyle(fontWeight: FontWeight.w700)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // Dialog: Confirm Delete Bank
  void _confirmDeleteBank(BuildContext context, BankAccount bank) {
    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.surface,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
          side: BorderSide(color: AppTheme.expenseCoral.withValues(alpha: 0.4)),
        ),
        title: Row(
          children: [
            Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: AppTheme.expenseCoral.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(10),
              ),
              child: Icon(Icons.delete_forever_rounded, color: AppTheme.expenseCoral, size: 22),
            ),
            const SizedBox(width: 12),
            Text("Delete Account", style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500)),
          ],
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              "Are you sure you want to delete ${bank.name} (${bank.accountNumber})?",
              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
            ),
            const SizedBox(height: 8),
            Text(
              "Current Balance: ${AppTheme.formatCurrency(bank.balance)}\nThis will remove the account from your net worth and synchronize with Supabase.",
              style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, height: 1.4),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
          ),
          ElevatedButton(
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.expenseCoral,
              foregroundColor: Colors.white,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
            ),
            onPressed: () {
              Navigator.pop(ctx);
              state.deleteBankAccount(bank.id);
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(
                  backgroundColor: AppTheme.surfaceLight,
                  behavior: SnackBarBehavior.floating,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  content: Text(
                    "Deleted ${bank.name} from bank accounts",
                    style: TextStyle(color: AppTheme.expenseCoral, fontWeight: FontWeight.w600),
                  ),
                ),
              );
            },
            child: const Text("Delete Account", style: TextStyle(fontWeight: FontWeight.w500)),
          ),
        ],
      ),
    );
  }

  // Bottom Sheet: Manage Bank Account Details & Actions
  void _showManageBankSheet(BuildContext context, BankAccount bank) {
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      backgroundColor: AppTheme.surface,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(26)),
      ),
      builder: (ctx) {
        return StatefulBuilder(
          builder: (sheetCtx, setSheetState) {
            final currentBank = state.getBankById(bank.id) ?? bank;

            return SingleChildScrollView(
              padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 20),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Center(
                    child: Container(
                      width: 40,
                      height: 4,
                      decoration: BoxDecoration(color: AppTheme.surfaceBorder, borderRadius: BorderRadius.circular(2)),
                    ),
                  ),
                  const SizedBox(height: 18),
                  Row(
                    children: [
                      Container(
                        padding: const EdgeInsets.all(10),
                        decoration: BoxDecoration(
                          color: currentBank.color.withValues(alpha: 0.2),
                          shape: BoxShape.circle,
                          border: Border.all(color: currentBank.color.withValues(alpha: 0.4)),
                        ),
                        child: Icon(currentBank.icon, color: currentBank.color, size: 22),
                      ),
                      const SizedBox(width: 14),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              currentBank.name,
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.w600),
                            ),
                            Text(
                              currentBank.accountNumber,
                              style: TextStyle(color: AppTheme.textMuted, fontSize: 12, fontFamily: 'monospace'),
                            ),
                          ],
                        ),
                      ),
                      Text(
                        AppTheme.formatCurrency(currentBank.balance),
                        style: TextStyle(color: currentBank.color, fontSize: 16, fontWeight: FontWeight.w700),
                      ),
                    ],
                  ),
                  const SizedBox(height: 20),

                  // Action: Card Colour Theme
                  Container(
                    padding: const EdgeInsets.all(14),
                    decoration: BoxDecoration(
                      color: AppTheme.surfaceLight,
                      borderRadius: BorderRadius.circular(16),
                      border: Border.all(color: currentBank.color.withValues(alpha: 0.35)),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            Row(
                              children: [
                                Icon(Icons.palette_outlined, color: currentBank.color, size: 18),
                                const SizedBox(width: 8),
                                Text(
                                  "Card Colour Theme",
                                  style: TextStyle(color: AppTheme.textPrimary, fontSize: 13, fontWeight: FontWeight.w600),
                                ),
                              ],
                            ),
                            Container(
                              width: 14,
                              height: 14,
                              decoration: BoxDecoration(
                                color: currentBank.color,
                                shape: BoxShape.circle,
                                border: Border.all(color: Colors.white, width: 1.5),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 10),
                        Wrap(
                          spacing: 8,
                          runSpacing: 8,
                          children: BankAccount.colorPresets.map((preset) {
                            final c = preset['color'] as Color;
                            final isSelected = currentBank.color.toARGB32() == c.toARGB32();
                            return GestureDetector(
                              onTap: () {
                                state.updateBankAccountColor(currentBank.id, c);
                                setSheetState(() {});
                              },
                              child: Container(
                                width: 30,
                                height: 30,
                                decoration: BoxDecoration(
                                  color: c,
                                  shape: BoxShape.circle,
                                  border: Border.all(
                                    color: isSelected ? Colors.white : Colors.transparent,
                                    width: 2.5,
                                  ),
                                  boxShadow: isSelected
                                      ? [
                                          BoxShadow(
                                            color: c.withValues(alpha: 0.6),
                                            blurRadius: 8,
                                            spreadRadius: 1,
                                          )
                                        ]
                                      : null,
                                ),
                                child: isSelected
                                    ? const Icon(Icons.check, size: 15, color: Colors.white)
                                    : null,
                              ),
                            );
                          }).toList(),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 16),
                  Divider(color: AppTheme.surfaceBorder, height: 1),
                  const SizedBox(height: 16),

              // Action 1: Add Money
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _showAddMoneyDialog(context, bank);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: AppTheme.primaryTeal.withValues(alpha: 0.12),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.add_circle_outline_rounded, color: AppTheme.primaryTeal, size: 22),
                      SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Add Money to Balance",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Top up, deposit, or record transfer into this bank",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.primaryTeal, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),

              if (state.bankAccounts.length >= 2) ...[
                // Action: Transfer Between Banks
                InkWell(
                  onTap: () {
                    Navigator.pop(ctx);
                    _showTransferMoneyDialog(context, bank);
                  },
                  borderRadius: BorderRadius.circular(16),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                    decoration: BoxDecoration(
                      color: const Color(0xFF38BDF8).withValues(alpha: 0.12),
                      borderRadius: BorderRadius.circular(16),
                      border: Border.all(color: const Color(0xFF38BDF8).withValues(alpha: 0.3)),
                    ),
                    child: Row(
                      children: [
                        Icon(Icons.swap_horiz_rounded, color: Color(0xFF38BDF8), size: 22),
                        SizedBox(width: 12),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                "Transfer to Another Bank",
                                style: TextStyle(color: Color(0xFF38BDF8), fontSize: 14, fontWeight: FontWeight.w600),
                              ),
                              Text(
                                "Move money to or from another bank without adding to expenses",
                                style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                              ),
                            ],
                          ),
                        ),
                        Icon(Icons.arrow_forward_ios_rounded, color: Color(0xFF38BDF8), size: 14),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 12),
              ],

              // Action 2: Minus / Withdraw Money
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _showMinusBankMoneyDialog(context, bank);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: Colors.orange.withValues(alpha: 0.12),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: Colors.orange.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      const Icon(Icons.remove_circle_outline_rounded, color: Colors.orangeAccent, size: 22),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Minus / Withdraw Money",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Withdraw cash or deduct balance from this bank",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      const Icon(Icons.arrow_forward_ios_rounded, color: Colors.orangeAccent, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),

              // Action 3: Delete Bank Account
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _confirmDeleteBank(context, bank);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: AppTheme.expenseCoral.withValues(alpha: 0.08),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.expenseCoral.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.delete_outline_rounded, color: AppTheme.expenseCoral, size: 22),
                      SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Delete Bank Account",
                              style: TextStyle(color: AppTheme.expenseCoral, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Permanently remove this account and sync with Supabase",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.expenseCoral, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 20),
            ],
          ),
        );
      },
    );
  },
);
}

  // Dialog: Add Loan
  void _showAddLoanDialog(BuildContext context) {
    final nameController = TextEditingController();
    final providerController = TextEditingController();
    final totalController = TextEditingController();
    final monthlyController = TextEditingController();
    String loanType = 'Vehicle';
    String? errorWhere;
    String? errorWhy;

    final typeOptions = [
      {'value': 'Vehicle', 'label': 'Vehicle', 'icon': Icons.directions_car_rounded},
      {'value': 'Housing', 'label': 'Housing', 'icon': Icons.home_rounded},
      {'value': 'Education', 'label': 'Education', 'icon': Icons.school_rounded},
      {'value': 'Personal/BNPL', 'label': 'Personal / BNPL', 'icon': Icons.credit_card_rounded},
    ];

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(16),
                side: BorderSide(color: AppTheme.surfaceBorder),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: AppTheme.expenseCoral.withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: const Icon(Icons.account_balance_wallet_outlined, color: AppTheme.expenseCoral, size: 20),
                  ),
                  const SizedBox(width: 10),
                  Text(
                    "Add Liability",
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 18,
                      fontWeight: FontWeight.w600,
                      letterSpacing: -0.4,
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    if (errorWhere != null && errorWhy != null) ...[
                      BluppFieldError(where: errorWhere!, why: errorWhy!),
                      const SizedBox(height: 12),
                    ],
                    Text(
                      "Category",
                      style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w500),
                    ),
                    const SizedBox(height: 8),
                    BluppBoxedSegment<String>(
                      selectedValue: loanType,
                      options: typeOptions,
                      onChanged: (val) => setDialogState(() => loanType = val),
                      activeColor: AppTheme.expenseCoral,
                    ),
                    const SizedBox(height: 16),
                    TextField(
                      controller: nameController,
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Loan / Debt Name",
                        hintText: "e.g. Car Loan, Shopee PayLater, PTPTN",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: providerController,
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Provider / Bank",
                        hintText: "e.g. Maybank, CIMB, Shopee, PTPTN",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: totalController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Total Remaining Balance (RM)",
                        hintText: "e.g. 15,000.00",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: monthlyController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Monthly Installment (RM)",
                        hintText: "e.g. 450.00",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.expenseCoral,
                    foregroundColor: Colors.white,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                  ),
                  onPressed: () {
                    final name = nameController.text.trim();
                    final provider = providerController.text.trim();
                    final total = double.tryParse(totalController.text.trim()) ?? 0.0;
                    final monthly = double.tryParse(monthlyController.text.trim()) ?? 0.0;

                    if (name.isEmpty) {
                      setDialogState(() {
                        errorWhere = "Loan / Debt Name";
                        errorWhy = "Please enter what this debt or commitment is for.";
                      });
                      return;
                    }
                    if (total <= 0) {
                      setDialogState(() {
                        errorWhere = "Remaining Balance";
                        errorWhy = "Please enter a valid balance amount greater than RM 0.00.";
                      });
                      return;
                    }
                    if (monthly <= 0) {
                      setDialogState(() {
                        errorWhere = "Monthly Installment";
                        errorWhy = "Please enter the required monthly payment amount.";
                      });
                      return;
                    }

                    IconData iconForType(String type) {
                      switch (type) {
                        case 'Vehicle':
                          return Icons.directions_car_rounded;
                        case 'Housing':
                          return Icons.home_rounded;
                        case 'Education':
                          return Icons.school_rounded;
                        case 'Personal/BNPL':
                        default:
                          return Icons.credit_card_rounded;
                      }
                    }

                    state.addLoan(
                      name,
                      provider.isEmpty ? 'Credit Provider' : provider,
                      total,
                      monthly,
                      15,
                      icon: iconForType(loanType),
                      color: AppTheme.expenseCoral,
                    );
                    Navigator.pop(ctx);
                  },
                  child: const Text("Save Liability", style: TextStyle(fontWeight: FontWeight.w600)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // ===========================================================================
  // INVESTMENTS & SAVINGS MANAGEMENT (MINUS, ADD, DELETE, SHEET)
  // ===========================================================================

  // Bottom Sheet: Manage Investment Details & Actions
  void _showManageInvestmentSheet(BuildContext context, InvestmentItem inv) {
    showModalBottomSheet(
      context: context,
      backgroundColor: AppTheme.surface,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(26)),
      ),
      builder: (ctx) {
        return Padding(
          padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 20),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Center(
                child: Container(
                  width: 40,
                  height: 4,
                  decoration: BoxDecoration(color: AppTheme.surfaceBorder, borderRadius: BorderRadius.circular(2)),
                ),
              ),
              const SizedBox(height: 18),
              Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(10),
                    decoration: BoxDecoration(
                      color: inv.color.withValues(alpha: 0.2),
                      shape: BoxShape.circle,
                    ),
                    child: Icon(inv.icon, color: inv.color, size: 22),
                  ),
                  const SizedBox(width: 14),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          inv.name,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.w500),
                        ),
                        Row(
                          children: [
                            Text(
                              inv.institution,
                              style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                            ),
                            const SizedBox(width: 8),
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
                              decoration: BoxDecoration(
                                color: AppTheme.primaryTeal.withValues(alpha: 0.15),
                                borderRadius: BorderRadius.circular(6),
                              ),
                              child: Text(
                                "+${inv.returnRateAnnual}% p.a.",
                                style: TextStyle(color: AppTheme.primaryTeal,
                                  fontSize: 10,
                                  fontWeight: FontWeight.w500,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                  Text(
                    AppTheme.formatCurrency(inv.balance),
                    style: TextStyle(color: inv.color, fontSize: 16, fontWeight: FontWeight.w600),
                  ),
                ],
              ),
              const SizedBox(height: 24),
              Divider(color: AppTheme.surfaceBorder, height: 1),
              const SizedBox(height: 18),

              // Action 1: Minus / Withdraw Amount
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _showMinusInvestmentDialog(context, inv);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: Colors.orange.withValues(alpha: 0.1),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: Colors.orange.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      const Icon(Icons.remove_circle_outline_rounded, color: Colors.orangeAccent, size: 22),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Minus / Withdraw Amount",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Withdraw funds, optionally transfer to a bank account",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      const Icon(Icons.arrow_forward_ios_rounded, color: Colors.orangeAccent, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),

              // Action 2: Add Money / Deposit
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _showAddInvestmentMoneyDialog(context, inv);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: AppTheme.primaryTeal.withValues(alpha: 0.12),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.add_circle_outline_rounded, color: AppTheme.primaryTeal, size: 22),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Add Money to Balance",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Top up or deposit funds into this investment",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.primaryTeal, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),

              // Action 3: Delete Investment
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _confirmDeleteInvestment(context, inv);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: AppTheme.expenseCoral.withValues(alpha: 0.08),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.expenseCoral.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.delete_outline_rounded, color: AppTheme.expenseCoral, size: 22),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Delete Investment / Savings",
                              style: TextStyle(color: AppTheme.expenseCoral, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Permanently remove from portfolio and sync with Supabase",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.expenseCoral, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 20),
            ],
          ),
        );
      },
    );
  }

  // Dialog: Minus / Withdraw from Investment
  void _showMinusInvestmentDialog(BuildContext context, InvestmentItem inv) {
    final amountController = TextEditingController();
    final noteController = TextEditingController(text: "Withdrawal from ${inv.name}");
    String? selectedBankId;

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            final double currentAmount = double.tryParse(amountController.text.trim()) ?? 0.0;
            final double remainingBalance = (inv.balance - currentAmount).clamp(0.0, double.infinity);

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(22),
                side: BorderSide(color: Colors.orange.withValues(alpha: 0.4)),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: Colors.orange.withValues(alpha: 0.2),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: const Icon(Icons.remove_circle_outline, color: Colors.orangeAccent, size: 22),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          "Minus / Withdraw",
                          style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 16),
                        ),
                        Text(
                          inv.name,
                          style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Balance status
                    Container(
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(color: AppTheme.surfaceBorder),
                      ),
                      child: Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text("Current Balance", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(inv.balance), style: TextStyle(color: inv.color, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                          const Icon(Icons.arrow_forward, color: Colors.grey, size: 16),
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: [
                              Text("After Minus", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(remainingBalance), style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),

                    // Quick Chips
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        for (final chip in [
                          {"label": "+RM 50", "amt": 50.0},
                          {"label": "+RM 100", "amt": 100.0},
                          {"label": "+RM 500", "amt": 500.0},
                          {"label": "All", "amt": inv.balance},
                        ])
                          InkWell(
                            onTap: () {
                              setDialogState(() {
                                amountController.text = (chip["amt"] as double).toStringAsFixed(0);
                              });
                            },
                            borderRadius: BorderRadius.circular(8),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                              decoration: BoxDecoration(
                                color: Colors.orange.withValues(alpha: 0.12),
                                borderRadius: BorderRadius.circular(8),
                                border: Border.all(color: Colors.orange.withValues(alpha: 0.3)),
                              ),
                              child: Text(
                                chip["label"] as String,
                                style: const TextStyle(color: Colors.orangeAccent, fontSize: 11, fontWeight: FontWeight.w500),
                              ),
                            ),
                          ),
                      ],
                    ),
                    const SizedBox(height: 16),

                    // Amount input
                    TextField(
                      controller: amountController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      autofocus: true,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.bold),
                      onChanged: (_) => setDialogState(() {}),
                      decoration: InputDecoration(
                        labelText: "Amount to Withdraw (RM)",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: const Icon(Icons.money_off_rounded, color: Colors.orangeAccent),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Transfer to Bank Dropdown
                    Text("Deposit Withdrawn Funds Into:", style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String?>(
                          value: selectedBankId,
                          isExpanded: true,
                          dropdownColor: AppTheme.surface,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                          items: [
                            const DropdownMenuItem<String?>(
                              value: null,
                              child: Text("None / Cash Withdrawal"),
                            ),
                            ...state.bankAccounts.map((bank) {
                              return DropdownMenuItem<String?>(
                                value: bank.id,
                                child: Text("${bank.name} (${AppTheme.formatCurrency(bank.balance)})"),
                              );
                            }),
                          ],
                          onChanged: (val) {
                            setDialogState(() {
                              selectedBankId = val;
                            });
                          },
                        ),
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Note input
                    TextField(
                      controller: noteController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                      decoration: InputDecoration(
                        labelText: "Note / Description",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.edit_note_rounded, color: AppTheme.textMuted),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: Colors.orangeAccent,
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  ),
                  onPressed: () {
                    final amount = double.tryParse(amountController.text.trim()) ?? 0.0;
                    if (amount > 0) {
                      state.minusInvestmentBalance(
                        inv.id,
                        amount,
                        toBankId: selectedBankId,
                        note: noteController.text.trim(),
                      );
                      Navigator.pop(ctx);
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          backgroundColor: AppTheme.surfaceLight,
                          behavior: SnackBarBehavior.floating,
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                          content: Row(
                            children: [
                              const Icon(Icons.check_circle_rounded, color: Colors.orangeAccent, size: 18),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  "Withdrew ${AppTheme.formatCurrency(amount)} from ${inv.name}",
                                  style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                                ),
                              ),
                            ],
                          ),
                        ),
                      );
                    }
                  },
                  child: const Text("Confirm Minus", style: TextStyle(fontWeight: FontWeight.w500)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // Dialog: Add Money / Deposit to Investment
  void _showAddInvestmentMoneyDialog(BuildContext context, InvestmentItem inv) {
    final amountController = TextEditingController();
    final noteController = TextEditingController(text: "Deposit to ${inv.name}");
    String? selectedBankId;

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            final double currentAmount = double.tryParse(amountController.text.trim()) ?? 0.0;
            final double newBalance = inv.balance + currentAmount;

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(22),
                side: BorderSide(color: AppTheme.primaryTeal.withValues(alpha: 0.4)),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: AppTheme.primaryTeal.withValues(alpha: 0.2),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: Icon(Icons.add_circle_outline, color: AppTheme.primaryTeal, size: 22),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          "Add Money / Deposit",
                          style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 16),
                        ),
                        Text(
                          inv.name,
                          style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Balance status
                    Container(
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(color: AppTheme.surfaceBorder),
                      ),
                      child: Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text("Current Balance", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(inv.balance), style: TextStyle(color: inv.color, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                          const Icon(Icons.arrow_forward, color: Colors.grey, size: 16),
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: [
                              Text("After Deposit", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(newBalance), style: TextStyle(color: AppTheme.primaryTeal, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),

                    // Quick Chips
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [50.0, 100.0, 500.0, 1000.0].map((amt) {
                        return InkWell(
                          onTap: () {
                            setDialogState(() {
                              amountController.text = amt.toStringAsFixed(0);
                            });
                          },
                          borderRadius: BorderRadius.circular(8),
                          child: Container(
                            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                            decoration: BoxDecoration(
                              color: AppTheme.primaryTeal.withValues(alpha: 0.12),
                              borderRadius: BorderRadius.circular(8),
                              border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.3)),
                            ),
                            child: Text(
                              "+RM ${amt.toInt()}",
                              style: TextStyle(color: AppTheme.primaryTeal, fontSize: 11, fontWeight: FontWeight.w500),
                            ),
                          ),
                        );
                      }).toList(),
                    ),
                    const SizedBox(height: 16),

                    // Amount input
                    TextField(
                      controller: amountController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      autofocus: true,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.bold),
                      onChanged: (_) => setDialogState(() {}),
                      decoration: InputDecoration(
                        labelText: "Amount to Add (RM)",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.payments_outlined, color: AppTheme.primaryTeal),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Deduct from Bank Dropdown
                    Text("Deduct Funds From (Optional):", style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String?>(
                          value: selectedBankId,
                          isExpanded: true,
                          dropdownColor: AppTheme.surface,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                          items: [
                            const DropdownMenuItem<String?>(
                              value: null,
                              child: Text("None / External Funds"),
                            ),
                            ...state.bankAccounts.map((bank) {
                              return DropdownMenuItem<String?>(
                                value: bank.id,
                                child: Text("${bank.name} (${AppTheme.formatCurrency(bank.balance)})"),
                              );
                            }),
                          ],
                          onChanged: (val) {
                            setDialogState(() {
                              selectedBankId = val;
                            });
                          },
                        ),
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Note input
                    TextField(
                      controller: noteController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                      decoration: InputDecoration(
                        labelText: "Note / Description",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.edit_note_rounded, color: AppTheme.textMuted),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.primaryTeal,
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  ),
                  onPressed: () {
                    final amount = double.tryParse(amountController.text.trim()) ?? 0.0;
                    if (amount > 0) {
                      state.addMoneyToInvestment(
                        inv.id,
                        amount,
                        fromBankId: selectedBankId,
                        note: noteController.text.trim(),
                      );
                      Navigator.pop(ctx);
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          backgroundColor: AppTheme.surfaceLight,
                          behavior: SnackBarBehavior.floating,
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                          content: Row(
                            children: [
                              Icon(Icons.check_circle_rounded, color: AppTheme.primaryTeal, size: 18),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  "Added ${AppTheme.formatCurrency(amount)} to ${inv.name}",
                                  style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                                ),
                              ),
                            ],
                          ),
                        ),
                      );
                    }
                  },
                  child: const Text("Confirm Deposit", style: TextStyle(fontWeight: FontWeight.w500)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // Dialog: Confirm Delete Investment
  void _confirmDeleteInvestment(BuildContext context, InvestmentItem inv) {
    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.surface,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
          side: BorderSide(color: AppTheme.expenseCoral.withValues(alpha: 0.4)),
        ),
        title: Row(
          children: [
            Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: AppTheme.expenseCoral.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(10),
              ),
              child: Icon(Icons.delete_forever_rounded, color: AppTheme.expenseCoral, size: 22),
            ),
            const SizedBox(width: 12),
            Text("Delete Investment", style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500)),
          ],
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              "Are you sure you want to delete ${inv.name} (${inv.institution})?",
              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
            ),
            const SizedBox(height: 8),
            Text(
              "Current Balance: ${AppTheme.formatCurrency(inv.balance)}\nThis will permanently remove this asset from your portfolio and synchronize with Supabase.",
              style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, height: 1.4),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
          ),
          ElevatedButton(
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.expenseCoral,
              foregroundColor: Colors.white,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
            ),
            onPressed: () {
              Navigator.pop(ctx);
              state.deleteInvestment(inv.id);
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(
                  backgroundColor: AppTheme.surfaceLight,
                  behavior: SnackBarBehavior.floating,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  content: Text(
                    "Deleted ${inv.name} from investments",
                    style: TextStyle(color: AppTheme.expenseCoral, fontWeight: FontWeight.w600),
                  ),
                ),
              );
            },
            child: const Text("Delete Investment", style: TextStyle(fontWeight: FontWeight.w500)),
          ),
        ],
      ),
    );
  }

  // Dialog: Add Investment or Savings
  void _showAddInvestmentDialog(BuildContext context) {
    final nameController = TextEditingController();
    final institutionController = TextEditingController();
    final balanceController = TextEditingController();
    final returnController = TextEditingController(text: "5.0");
    String assetType = 'Fixed/ASNB';
    String? selectedBankId;
    String? errorWhere;
    String? errorWhy;

    final typeOptions = [
      {'value': 'Fixed/ASNB', 'label': 'Fixed/ASNB', 'icon': Icons.account_balance_rounded},
      {'value': 'Stocks/ETF', 'label': 'Stocks/ETF', 'icon': Icons.trending_up_rounded},
      {'value': 'Crypto', 'label': 'Crypto', 'icon': Icons.currency_bitcoin_rounded},
      {'value': 'High Yield', 'label': 'High Yield', 'icon': Icons.savings_rounded},
    ];

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            final double initialBal = double.tryParse(balanceController.text.trim()) ?? 0.0;
            final selectedBank = selectedBankId != null ? state.getBankById(selectedBankId!) : null;

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(16),
                side: BorderSide(color: AppTheme.surfaceBorder),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: AppTheme.primaryTeal.withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: const Icon(Icons.savings_outlined, color: AppTheme.primaryTeal, size: 20),
                  ),
                  const SizedBox(width: 10),
                  Text(
                    "Add Investment",
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 18,
                      fontWeight: FontWeight.w600,
                      letterSpacing: -0.4,
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    if (errorWhere != null && errorWhy != null) ...[
                      BluppFieldError(where: errorWhere!, why: errorWhy!),
                      const SizedBox(height: 12),
                    ],
                    Text(
                      "Asset Category",
                      style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w500),
                    ),
                    const SizedBox(height: 8),
                    BluppBoxedSegment<String>(
                      selectedValue: assetType,
                      options: typeOptions,
                      onChanged: (val) => setDialogState(() => assetType = val),
                      activeColor: AppTheme.primaryTeal,
                    ),
                    const SizedBox(height: 16),
                    TextField(
                      controller: nameController,
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Investment / Asset Name",
                        hintText: "e.g. ASNB Amanah Saham, Tabung Haji, Versa",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: institutionController,
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Institution / Provider",
                        hintText: "e.g. Permodalan Nasional Berhad, Versa Asia",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),
                    TextField(
                      controller: balanceController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      style: TextStyle(color: AppTheme.textPrimary),
                      onChanged: (_) => setDialogState(() {}),
                      decoration: InputDecoration(
                        labelText: "Initial Balance (RM)",
                        hintText: "e.g. 5,000.00",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 12),

                    // Deduct from existing Bank Account
                    Text(
                      "Fund From Bank Account (Optional)",
                      style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w600),
                    ),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(
                          color: selectedBankId != null
                              ? AppTheme.primaryTeal.withValues(alpha: 0.5)
                              : AppTheme.surfaceBorder,
                        ),
                      ),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String?>(
                          value: selectedBankId,
                          isExpanded: true,
                          dropdownColor: AppTheme.surface,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                          items: [
                            const DropdownMenuItem<String?>(
                              value: null,
                              child: Text("None / External Funds (No Bank Deduction)"),
                            ),
                            ...state.bankAccounts.map((bank) {
                              return DropdownMenuItem<String?>(
                                value: bank.id,
                                child: Text("${bank.name} (${AppTheme.formatCurrency(bank.balance)})"),
                              );
                            }),
                          ],
                          onChanged: (val) {
                            setDialogState(() {
                              selectedBankId = val;
                            });
                          },
                        ),
                      ),
                    ),
                    if (selectedBank != null) ...[
                      const SizedBox(height: 8),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                        decoration: BoxDecoration(
                          color: AppTheme.primaryTeal.withValues(alpha: 0.1),
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.3)),
                        ),
                        child: Row(
                          children: [
                            Icon(Icons.sync_alt_rounded, color: AppTheme.primaryTeal, size: 16),
                            const SizedBox(width: 8),
                            Expanded(
                              child: Text(
                                initialBal > 0
                                    ? "Deduct ${AppTheme.formatCurrency(initialBal)} from ${selectedBank.name}. New bank balance: ${AppTheme.formatCurrency((selectedBank.balance - initialBal).clamp(0.0, double.infinity))}"
                                    : "Funds will be deducted from ${selectedBank.name} (${AppTheme.formatCurrency(selectedBank.balance)}).",
                                style: TextStyle(color: AppTheme.primaryTeal, fontSize: 11, fontWeight: FontWeight.w500),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                    const SizedBox(height: 12),
                    TextField(
                      controller: returnController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      style: TextStyle(color: AppTheme.textPrimary),
                      decoration: InputDecoration(
                        labelText: "Estimated Annual Return (% p.a.)",
                        hintText: "e.g. 5.25",
                        hintStyle: TextStyle(color: AppTheme.textMuted.withValues(alpha: 0.5), fontSize: 13),
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.primaryTeal,
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(10)),
                  ),
                  onPressed: () {
                    final name = nameController.text.trim();
                    final institution = institutionController.text.trim();
                    final balance = double.tryParse(balanceController.text.trim()) ?? 0.0;
                    final returnRate = double.tryParse(returnController.text.trim()) ?? 5.0;

                    if (name.isEmpty) {
                      setDialogState(() {
                        errorWhere = "Investment Name";
                        errorWhy = "Please enter what this asset or portfolio is called.";
                      });
                      return;
                    }
                    if (balance <= 0) {
                      setDialogState(() {
                        errorWhere = "Initial Balance";
                        errorWhy = "Please enter a valid starting balance greater than RM 0.00.";
                      });
                      return;
                    }

                    IconData assetIcon = Icons.savings_outlined;
                    if (assetType == 'Stocks/ETF') assetIcon = Icons.trending_up_rounded;
                    if (assetType == 'Crypto') assetIcon = Icons.currency_bitcoin_rounded;
                    if (assetType == 'Fixed/ASNB') assetIcon = Icons.account_balance_rounded;

                    state.addInvestment(
                      InvestmentItem(
                        id: 'inv_${DateTime.now().millisecondsSinceEpoch}',
                        name: name,
                        institution: institution.isEmpty ? 'Financial Institution' : institution,
                        balance: balance,
                        returnRateAnnual: returnRate,
                        notes: 'Added to portfolio',
                        icon: assetIcon,
                        color: AppTheme.primaryTeal,
                      ),
                      fromBankId: selectedBankId,
                    );
                    Navigator.pop(ctx);

                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(
                        backgroundColor: AppTheme.surfaceLight,
                        behavior: SnackBarBehavior.floating,
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                        content: Row(
                          children: [
                            Icon(Icons.check_circle_rounded, color: AppTheme.primaryTeal, size: 18),
                            const SizedBox(width: 8),
                            Expanded(
                              child: Text(
                                selectedBank != null
                                    ? "Investment '$name' created & funded ${AppTheme.formatCurrency(balance)} from ${selectedBank.name}"
                                    : "Investment '$name' created (${AppTheme.formatCurrency(balance)})",
                                style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                              ),
                            ),
                          ],
                        ),
                      ),
                    );
                  },
                  child: const Text("Save Investment", style: TextStyle(fontWeight: FontWeight.w600)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // ===========================================================================
  // LOANS & LIABILITIES MANAGEMENT (MINUS, DELETE, SHEET)
  // ===========================================================================

  // Bottom Sheet: Manage Loan Details & Actions
  void _showManageLoanSheet(BuildContext context, LoanItem loan) {
    showModalBottomSheet(
      context: context,
      backgroundColor: AppTheme.surface,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(26)),
      ),
      builder: (ctx) {
        return Padding(
          padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 20),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Center(
                child: Container(
                  width: 40,
                  height: 4,
                  decoration: BoxDecoration(color: AppTheme.surfaceBorder, borderRadius: BorderRadius.circular(2)),
                ),
              ),
              const SizedBox(height: 18),
              Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(10),
                    decoration: BoxDecoration(
                      color: loan.color.withValues(alpha: 0.2),
                      shape: BoxShape.circle,
                    ),
                    child: Icon(loan.icon, color: loan.color, size: 22),
                  ),
                  const SizedBox(width: 14),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          loan.name,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.w500),
                        ),
                        Row(
                          children: [
                            Text(
                              loan.provider,
                              style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                            ),
                            const SizedBox(width: 8),
                            Container(
                              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 1),
                              decoration: BoxDecoration(
                                color: loan.color.withValues(alpha: 0.15),
                                borderRadius: BorderRadius.circular(6),
                              ),
                              child: Text(
                                "Due ${loan.dueDayOfMonth}th • ${AppTheme.formatCurrency(loan.monthlyInstallment)}/mo",
                                style: TextStyle(
                                  color: loan.color,
                                  fontSize: 10,
                                  fontWeight: FontWeight.w500,
                                ),
                              ),
                            ),
                          ],
                        ),
                      ],
                    ),
                  ),
                  Column(
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: [
                      Text(
                        AppTheme.formatCurrency(loan.remainingBalance),
                        style: TextStyle(color: loan.color, fontSize: 16, fontWeight: FontWeight.w600),
                      ),
                      Text("Remaining Debt", style: TextStyle(color: AppTheme.textMuted, fontSize: 10)),
                    ],
                  ),
                ],
              ),
              const SizedBox(height: 24),
              Divider(color: AppTheme.surfaceBorder, height: 1),
              const SizedBox(height: 18),

              // Action 1: Minus / Pay Down Loan
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _showMinusLoanDialog(context, loan);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: AppTheme.primaryTeal.withValues(alpha: 0.12),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.remove_circle_outline_rounded, color: AppTheme.primaryTeal, size: 22),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Minus / Pay Down Loan",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Pay off principal or monthly installment, boosts your Net Worth",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.primaryTeal, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),

              // Action 2: Delete Loan
              InkWell(
                onTap: () {
                  Navigator.pop(ctx);
                  _confirmDeleteLoan(context, loan);
                },
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
                  decoration: BoxDecoration(
                    color: AppTheme.expenseCoral.withValues(alpha: 0.08),
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: AppTheme.expenseCoral.withValues(alpha: 0.3)),
                  ),
                  child: Row(
                    children: [
                      Icon(Icons.delete_outline_rounded, color: AppTheme.expenseCoral, size: 22),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              "Delete Loan / Liability",
                              style: TextStyle(color: AppTheme.expenseCoral, fontSize: 14, fontWeight: FontWeight.w500),
                            ),
                            Text(
                              "Permanently remove this commitment and eliminate debt from Net Worth",
                              style: TextStyle(color: AppTheme.textSecondary, fontSize: 11),
                            ),
                          ],
                        ),
                      ),
                      Icon(Icons.arrow_forward_ios_rounded, color: AppTheme.expenseCoral, size: 14),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 20),
            ],
          ),
        );
      },
    );
  }

  // Dialog: Minus / Pay Down Loan
  void _showMinusLoanDialog(BuildContext context, LoanItem loan) {
    final amountController = TextEditingController();
    final noteController = TextEditingController(text: "Repayment for ${loan.name}");
    String? selectedBankId;

    showDialog(
      context: context,
      builder: (ctx) {
        return StatefulBuilder(
          builder: (dialogCtx, setDialogState) {
            final double currentAmount = double.tryParse(amountController.text.trim()) ?? 0.0;
            final double remainingDebt = (loan.remainingBalance - currentAmount).clamp(0.0, double.infinity);

            return AlertDialog(
              backgroundColor: AppTheme.surface,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(22),
                side: BorderSide(color: AppTheme.primaryTeal.withValues(alpha: 0.4)),
              ),
              title: Row(
                children: [
                  Container(
                    padding: const EdgeInsets.all(8),
                    decoration: BoxDecoration(
                      color: AppTheme.primaryTeal.withValues(alpha: 0.2),
                      borderRadius: BorderRadius.circular(10),
                    ),
                    child: Icon(Icons.remove_circle_outline, color: AppTheme.primaryTeal, size: 22),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          "Minus / Pay Down Loan",
                          style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500, fontSize: 16),
                        ),
                        Text(
                          loan.name,
                          style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ],
                    ),
                  ),
                ],
              ),
              content: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Banner explaining Net Worth boost
                    Container(
                      padding: const EdgeInsets.all(10),
                      decoration: BoxDecoration(
                        color: AppTheme.primaryTeal.withValues(alpha: 0.1),
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.25)),
                      ),
                      child: Row(
                        children: [
                          Icon(Icons.trending_up_rounded, color: AppTheme.primaryTeal, size: 18),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              "Paying down liabilities directly increases your Total Net Worth!",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 11, fontWeight: FontWeight.w600),
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Debt status
                    Container(
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(12),
                        border: Border.all(color: AppTheme.surfaceBorder),
                      ),
                      child: Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text("Current Debt", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(AppTheme.formatCurrency(loan.remainingBalance), style: TextStyle(color: loan.color, fontWeight: FontWeight.w500, fontSize: 14)),
                            ],
                          ),
                          const Icon(Icons.arrow_forward, color: Colors.grey, size: 16),
                          Column(
                            crossAxisAlignment: CrossAxisAlignment.end,
                            children: [
                              Text("After Repayment", style: TextStyle(color: AppTheme.textMuted, fontSize: 11)),
                              Text(
                                remainingDebt == 0 ? "FULLY PAID!" : AppTheme.formatCurrency(remainingDebt),
                                style: TextStyle(
                                  color: remainingDebt == 0 ? AppTheme.primaryTeal : Colors.white,
                                  fontWeight: FontWeight.w500,
                                  fontSize: 14,
                                ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),

                    // Quick Chips
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        for (final chip in [
                          {"label": "+RM 50", "amt": 50.0},
                          {"label": "+RM 100", "amt": 100.0},
                          if (loan.monthlyInstallment > 0)
                            {"label": "Monthly (${loan.monthlyInstallment.toInt()})", "amt": loan.monthlyInstallment},
                          {"label": "Full Payoff", "amt": loan.remainingBalance},
                        ])
                          InkWell(
                            onTap: () {
                              setDialogState(() {
                                amountController.text = (chip["amt"] as double).toStringAsFixed(0);
                              });
                            },
                            borderRadius: BorderRadius.circular(8),
                            child: Container(
                              padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                              decoration: BoxDecoration(
                                color: AppTheme.primaryTeal.withValues(alpha: 0.12),
                                borderRadius: BorderRadius.circular(8),
                                border: Border.all(color: AppTheme.primaryTeal.withValues(alpha: 0.3)),
                              ),
                              child: Text(
                                chip["label"] as String,
                                style: TextStyle(color: AppTheme.primaryTeal, fontSize: 11, fontWeight: FontWeight.w500),
                              ),
                            ),
                          ),
                      ],
                    ),
                    const SizedBox(height: 16),

                    // Amount input
                    TextField(
                      controller: amountController,
                      keyboardType: const TextInputType.numberWithOptions(decimal: true),
                      autofocus: true,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 16, fontWeight: FontWeight.bold),
                      onChanged: (_) => setDialogState(() {}),
                      decoration: InputDecoration(
                        labelText: "Amount to Minus / Pay Down (RM)",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.payment_rounded, color: AppTheme.primaryTeal),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Deduct from Bank Dropdown
                    Text("Deduct Repayment From (Optional):", style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, fontWeight: FontWeight.w600)),
                    const SizedBox(height: 6),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: AppTheme.surfaceLight,
                        borderRadius: BorderRadius.circular(10),
                      ),
                      child: DropdownButtonHideUnderline(
                        child: DropdownButton<String?>(
                          value: selectedBankId,
                          isExpanded: true,
                          dropdownColor: AppTheme.surface,
                          style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                          items: [
                            const DropdownMenuItem<String?>(
                              value: null,
                              child: Text("None / Paid Outside Blupp"),
                            ),
                            ...state.bankAccounts.map((bank) {
                              return DropdownMenuItem<String?>(
                                value: bank.id,
                                child: Text("${bank.name} (${AppTheme.formatCurrency(bank.balance)})"),
                              );
                            }),
                          ],
                          onChanged: (val) {
                            setDialogState(() {
                              selectedBankId = val;
                            });
                          },
                        ),
                      ),
                    ),
                    const SizedBox(height: 14),

                    // Note input
                    TextField(
                      controller: noteController,
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 13),
                      decoration: InputDecoration(
                        labelText: "Note / Description",
                        labelStyle: TextStyle(color: AppTheme.textSecondary),
                        prefixIcon: Icon(Icons.edit_note_rounded, color: AppTheme.textMuted),
                        filled: true,
                        fillColor: AppTheme.surfaceLight,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide.none),
                      ),
                    ),
                  ],
                ),
              ),
              actions: [
                TextButton(
                  onPressed: () => Navigator.pop(ctx),
                  child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
                ),
                ElevatedButton(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.primaryTeal,
                    foregroundColor: Colors.black,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  ),
                  onPressed: () {
                    final amount = double.tryParse(amountController.text.trim()) ?? 0.0;
                    if (amount > 0) {
                      state.minusLoanBalance(
                        loan.id,
                        amount,
                        fromBankId: selectedBankId,
                        note: noteController.text.trim(),
                      );
                      Navigator.pop(ctx);
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          backgroundColor: AppTheme.surfaceLight,
                          behavior: SnackBarBehavior.floating,
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                          content: Row(
                            children: [
                              Icon(Icons.check_circle_rounded, color: AppTheme.primaryTeal, size: 18),
                              const SizedBox(width: 8),
                              Expanded(
                                child: Text(
                                  "Paid down ${AppTheme.formatCurrency(amount)} from ${loan.name}",
                                  style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500),
                                ),
                              ),
                            ],
                          ),
                        ),
                      );
                    }
                  },
                  child: const Text("Confirm Repayment", style: TextStyle(fontWeight: FontWeight.w500)),
                ),
              ],
            );
          },
        );
      },
    );
  }

  // Dialog: Confirm Delete Loan
  void _confirmDeleteLoan(BuildContext context, LoanItem loan) {
    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: AppTheme.surface,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
          side: BorderSide(color: AppTheme.expenseCoral.withValues(alpha: 0.4)),
        ),
        title: Row(
          children: [
            Container(
              padding: const EdgeInsets.all(8),
              decoration: BoxDecoration(
                color: AppTheme.expenseCoral.withValues(alpha: 0.15),
                borderRadius: BorderRadius.circular(10),
              ),
              child: Icon(Icons.delete_forever_rounded, color: AppTheme.expenseCoral, size: 22),
            ),
            const SizedBox(width: 12),
            Text("Delete Loan / Liability", style: TextStyle(color: AppTheme.textPrimary, fontWeight: FontWeight.w500)),
          ],
        ),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              "Are you sure you want to delete ${loan.name} (${loan.provider})?",
              style: TextStyle(color: AppTheme.textPrimary, fontSize: 14, fontWeight: FontWeight.w500),
            ),
            const SizedBox(height: 8),
            Text(
              "Remaining Debt: ${AppTheme.formatCurrency(loan.remainingBalance)}\nThis will permanently remove this commitment from your records and eliminate this liability from your Net Worth.",
              style: TextStyle(color: AppTheme.textSecondary, fontSize: 12, height: 1.4),
            ),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(ctx),
            child: Text("Cancel", style: TextStyle(color: AppTheme.textMuted)),
          ),
          ElevatedButton(
            style: ElevatedButton.styleFrom(
              backgroundColor: AppTheme.expenseCoral,
              foregroundColor: Colors.white,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
            ),
            onPressed: () {
              Navigator.pop(ctx);
              state.deleteLoan(loan.id);
              ScaffoldMessenger.of(context).showSnackBar(
                SnackBar(
                  backgroundColor: AppTheme.surfaceLight,
                  behavior: SnackBarBehavior.floating,
                  shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
                  content: Text(
                    "Deleted ${loan.name} from loans and liabilities",
                    style: TextStyle(color: AppTheme.expenseCoral, fontWeight: FontWeight.w600),
                  ),
                ),
              );
            },
            child: const Text("Delete Loan", style: TextStyle(fontWeight: FontWeight.w500)),
          ),
        ],
      ),
    );
  }
}

class _ThemeRadialWave extends StatefulWidget {
  final Offset origin;
  final Color color;
  final VoidCallback onDone;

  const _ThemeRadialWave({
    required this.origin,
    required this.color,
    required this.onDone,
  });

  @override
  State<_ThemeRadialWave> createState() => _ThemeRadialWaveState();
}

class _ThemeRadialWaveState extends State<_ThemeRadialWave>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 420),
    )
      ..addStatusListener((status) {
        if (status == AnimationStatus.completed) widget.onDone();
      })
      ..forward();
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final size = MediaQuery.sizeOf(context);
    final dx = math.max(widget.origin.dx, size.width - widget.origin.dx);
    final dy = math.max(widget.origin.dy, size.height - widget.origin.dy);
    final maxRadius = math.sqrt(dx * dx + dy * dy);

    return IgnorePointer(
      child: AnimatedBuilder(
        animation: _controller,
        builder: (context, _) {
          final t = AppTheme.easeOut.transform(_controller.value);
          final radius = maxRadius * t;
          final opacity = (1.0 - t).clamp(0.0, 1.0) * 0.65;
          return CustomPaint(
            size: size,
            painter: _RadialWavePainter(
              origin: widget.origin,
              radius: radius,
              color: widget.color.withValues(alpha: opacity),
            ),
          );
        },
      ),
    );
  }
}

class _RadialWavePainter extends CustomPainter {
  final Offset origin;
  final double radius;
  final Color color;

  _RadialWavePainter({
    required this.origin,
    required this.radius,
    required this.color,
  });

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawCircle(origin, radius, Paint()..color = color);
  }

  @override
  bool shouldRepaint(covariant _RadialWavePainter oldDelegate) =>
      oldDelegate.radius != radius || oldDelegate.color != color;
}
