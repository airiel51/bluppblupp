import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'models/finance_state.dart';
import 'theme/app_theme.dart';
import 'screens/home_screen.dart';
import 'screens/tracking_screen.dart';
import 'screens/analytics_screen.dart';
import 'screens/fomo_screen.dart';
import 'screens/sign_in_screen.dart';
import 'screens/profile_screen.dart';
import 'services/supabase_service.dart';
import 'services/gemini_service.dart';
import 'services/ios_shortcut_service.dart';
import 'widgets/blupp_avatar.dart';
import 'widgets/shortcut_transaction_sheet.dart';
import 'widgets/ai_quick_log_sheet.dart';
import 'widgets/blupp_search_dialog.dart';
import 'widgets/blupp_cookie_banner.dart';
import 'widgets/add_transaction_modal.dart';
import 'widgets/ai_receipt_scanner_sheet.dart';
import 'screens/not_found_screen.dart';
import 'screens/splash_screen.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // Make status bar transparent with light (white) icons — removes white bar on iOS
  SystemChrome.setSystemUIOverlayStyle(
    const SystemUiOverlayStyle(
      statusBarColor: Colors.transparent,
      statusBarBrightness: Brightness.dark,        // iOS: dark bg → light icons
      statusBarIconBrightness: Brightness.light,   // Android: light icons
    ),
  );
  // Load Gemini preferences in background; never block first frame.
  GeminiService.instance.init();
  // Bound Supabase init so slow networks cannot stall launch.
  await SupabaseService.instance.init().timeout(
    const Duration(milliseconds: 2200),
    onTimeout: () {},
  );
  runApp(const BluppApp());
}

/// Native iOS rubber-band scroll physics across all platforms.
class _IosScrollBehavior extends MaterialScrollBehavior {
  const _IosScrollBehavior();

  @override
  ScrollPhysics getScrollPhysics(BuildContext context) {
    return const BouncingScrollPhysics(parent: AlwaysScrollableScrollPhysics());
  }
}

class BluppApp extends StatefulWidget {
  final bool? initialAuthenticated;
  final bool? showSplash;

  const BluppApp({
    super.key,
    this.initialAuthenticated,
    this.showSplash,
  });

  @override
  State<BluppApp> createState() => _BluppAppState();
}

class _BluppAppState extends State<BluppApp> {
  late final FinanceState _financeState;
  late bool _isSplashVisible;
  bool? _lastIsDark;

  @override
  void initState() {
    super.initState();
    _financeState = FinanceState(initialAuthenticated: widget.initialAuthenticated);
    _financeState.syncWithSupabase();
    // Default to true for standard app launch (initialAuthenticated == null),
    // or when explicitly enabled via widget.showSplash.
    _isSplashVisible = widget.showSplash ?? (widget.initialAuthenticated == null);
  }

  void _onSplashFinished() {
    if (mounted) {
      setState(() {
        _isSplashVisible = false;
      });
    }
  }

  @override
  void dispose() {
    _financeState.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: _financeState,
      builder: (context, child) {
        final isDark = _financeState.themeMode == ThemeMode.dark;
        if (_lastIsDark != isDark) {
          _lastIsDark = isDark;
          SystemChrome.setSystemUIOverlayStyle(
            SystemUiOverlayStyle(
              statusBarColor: Colors.transparent,
              statusBarBrightness: isDark ? Brightness.dark : Brightness.light,
              statusBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
            ),
          );
        }

        return MaterialApp(
          title: 'Blupp AI Finance — Smart Personal Wealth & Expense Tracking',
          debugShowCheckedModeBanner: false,
          scrollBehavior: const _IosScrollBehavior(),
          theme: AppTheme.lightTheme,
          darkTheme: AppTheme.darkTheme,
          themeMode: _financeState.themeMode,
          onUnknownRoute: (settings) => MaterialPageRoute(
            builder: (_) => const BluppNotFoundScreen(),
          ),
          home: AnimatedSwitcher(
            duration: MediaQuery.disableAnimationsOf(context)
                ? Duration.zero
                : const Duration(milliseconds: 220),
            switchInCurve: AppTheme.easeOut,
            switchOutCurve: AppTheme.easeOut,
            child: _isSplashVisible
                ? SplashScreen(
                    key: const ValueKey('splash_screen'),
                    state: _financeState,
                    onFinish: _onSplashFinished,
                  )
                : (_financeState.isAuthenticated
                    ? MainNavigationShell(
                        key: const ValueKey('authenticated_shell'),
                        state: _financeState,
                      )
                    : SignInScreen(
                        key: const ValueKey('sign_in_screen'),
                        state: _financeState,
                      )),
          ),
        );
      },
    );
  }
}

class MainNavigationShell extends StatefulWidget {
  final FinanceState state;

  const MainNavigationShell({super.key, required this.state});

  @override
  State<MainNavigationShell> createState() => _MainNavigationShellState();
}

class _MainNavigationShellState extends State<MainNavigationShell> with WidgetsBindingObserver {
  int _currentTabIndex = 0;
  final Set<int> _loadedTabs = {0};

  @override
  void initState() {
    super.initState();
    _loadedTabs.add(_currentTabIndex);
    WidgetsBinding.instance.addObserver(this);

    WidgetsBinding.instance.addPostFrameCallback((_) {
      // 1. Listen for Apple Shortcut deep links (blupp://log?text=... or ?action=add)
      IosShortcutService.instance.init(
        financeState: widget.state,
        onTransactionDetected: (parsed, rawText) {
          if (!mounted) return;
          ShortcutTransactionSheet.show(
            context: context,
            parsed: parsed,
            rawText: rawText,
            state: widget.state,
            sourceLabel: 'Apple Shortcut Automation',
          );
        },
        onOpenQuickLog: () {
          if (!mounted) return;
          showModalBottomSheet(
            context: context,
            isScrollControlled: true,
            backgroundColor: Colors.transparent,
            builder: (_) => AiQuickLogSheet(state: widget.state),
          );
        },
      );

      // 2. Initial clipboard detection on launch
      _checkClipboard();
    });
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    IosShortcutService.instance.dispose();
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState lifecycle) {
    if (lifecycle == AppLifecycleState.resumed) {
      _checkClipboard();
    }
  }

  void _checkClipboard() async {
    final parsed = await IosShortcutService.instance.checkClipboardForTransaction(widget.state);
    if (parsed != null && mounted) {
      ShortcutTransactionSheet.show(
        context: context,
        parsed: parsed,
        rawText: "Copied: ${parsed.title} (RM ${parsed.amount.toStringAsFixed(2)})",
        state: widget.state,
        sourceLabel: 'Copied Bank Receipt / SMS',
      );
    }
  }

  void _navigateToTab(int index) {
    if (_currentTabIndex == index && _loadedTabs.contains(index)) return;
    HapticFeedback.selectionClick();
    setState(() {
      _currentTabIndex = index;
      _loadedTabs.add(index);
    });
  }

  @override
  Widget build(BuildContext context) {
    final bottomPadding = MediaQuery.paddingOf(context).bottom;
    // Height of the floating navbar: 68px content + top padding + bottom safe area
    final navbarHeight = 68.0 + bottomPadding.clamp(8.0, 40.0);

    return Focus(
      autofocus: true,
      onKeyEvent: (node, event) {
        if (event is KeyDownEvent) {
          final isCtrlOrCmd = HardwareKeyboard.instance.isControlPressed ||
              HardwareKeyboard.instance.isMetaPressed;
          if (isCtrlOrCmd && event.logicalKey == LogicalKeyboardKey.keyK) {
            BluppSearchDialog.show(
              context,
              state: widget.state,
              onNavigateTab: _navigateToTab,
            );
            return KeyEventResult.handled;
          }
        }
        return KeyEventResult.ignored;
      },
      child: Scaffold(
        extendBody: true,
        body: Stack(
          children: [
          // High-performance lazy-loaded tab content with smooth GPU-composited fade + scale
          Padding(
            padding: EdgeInsets.only(bottom: navbarHeight),
            child: AnimatedSwitcher(
              duration: MediaQuery.disableAnimationsOf(context)
                  ? Duration.zero
                  : AppTheme.motionBase,
              switchInCurve: AppTheme.easeOut,
              switchOutCurve: AppTheme.easeOut,
              transitionBuilder: (child, animation) {
                return FadeTransition(
                  opacity: animation,
                  child: ScaleTransition(
                    scale: Tween<double>(begin: 0.97, end: 1.0).animate(animation),
                    child: child,
                  ),
                );
              },
              child: KeyedSubtree(
                key: ValueKey(_currentTabIndex),
                child: switch (_currentTabIndex) {
                  0 => HomeScreen(
                      state: widget.state,
                      onNavigateTab: _navigateToTab,
                    ),
                  1 => TrackingScreen(state: widget.state),
                  2 => AnalyticsScreen(state: widget.state),
                  _ => ProfileScreen(state: widget.state),
                },
              ),
            ),
          ),

          // Floating obsidian pill navbar (responsive for mobile, iOS, and Web)
          Positioned(
            left: 16,
            right: 16,
            bottom: bottomPadding > 0 ? bottomPadding + 8 : 16,
            child: Align(
              alignment: Alignment.bottomCenter,
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 520),
                child: Container(
                  height: 68,
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(34),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(
                          alpha: AppTheme.isDark ? 0.45 : 0.10,
                        ),
                        blurRadius: 20,
                        spreadRadius: 0,
                        offset: const Offset(0, 8),
                      ),
                    ],
                  ),
                  child: Container(
                    height: 68,
                    padding: const EdgeInsets.symmetric(horizontal: 4),
                    decoration: BoxDecoration(
                      color: AppTheme.cream,
                      borderRadius: BorderRadius.circular(34),
                      border: Border.all(
                        color: Colors.black.withValues(alpha: 0.06),
                        width: 1.0,
                      ),
                    ),
                    child: Row(
                      children: [
                        _buildNavItem(
                          index: 0,
                          icon: Icons.home_outlined,
                          activeIcon: Icons.home_rounded,
                          label: 'Home',
                        ),
                        _buildNavItem(
                          index: 1,
                          icon: Icons.swap_horiz_rounded,
                          activeIcon: Icons.swap_horiz_rounded,
                          label: 'Transaction',
                        ),
                        _buildCenterAdd(context),
                        _buildNavItem(
                          index: 2,
                          icon: Icons.pie_chart_outline_rounded,
                          activeIcon: Icons.pie_chart_rounded,
                          label: 'Analytics',
                        ),
                        _buildProfileNavItem(index: 3),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
          // Floating privacy cookie banner
          const BluppCookieBanner(),
        ],
      ),
    ),
    );
  }

  Widget _buildNavItem({
    required int index,
    required IconData icon,
    required IconData activeIcon,
    required String label,
  }) {
    final isSelected = _currentTabIndex == index;
    return Expanded(
      child: Tooltip(
        message: label,
        child: MouseRegion(
          cursor: SystemMouseCursors.click,
          child: GestureDetector(
            key: ValueKey('nav_tab_$label'),
            behavior: HitTestBehavior.opaque,
            onTap: () => _navigateToTab(index),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                AnimatedContainer(
                  duration: AppTheme.motionFast,
                  curve: AppTheme.easeOut,
                  width: 38,
                  height: 28,
                  decoration: BoxDecoration(
                    color: isSelected ? AppTheme.accentLime : Colors.transparent,
                    borderRadius: BorderRadius.circular(14),
                  ),
                  child: Icon(
                    isSelected ? activeIcon : icon,
                    size: 20,
                    color: isSelected
                        ? AppTheme.textOnAccent
                        : const Color(0xFF6B6B73),
                  ),
                ),
                const SizedBox(height: 3),
                Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: isSelected
                        ? AppTheme.ink
                        : const Color(0xFF6B6B73),
                    fontSize: 10,
                    fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
                    letterSpacing: -0.1,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildProfileNavItem({required int index}) {
    final isSelected = _currentTabIndex == index;
    return Expanded(
      child: Tooltip(
        message: 'Profile',
        child: MouseRegion(
          cursor: SystemMouseCursors.click,
          child: GestureDetector(
            key: const ValueKey('nav_tab_Profile'),
            behavior: HitTestBehavior.opaque,
            onTap: () => _navigateToTab(index),
            child: Column(
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                AnimatedContainer(
                  duration: AppTheme.motionFast,
                  curve: AppTheme.easeOut,
                  padding: const EdgeInsets.all(2),
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    border: Border.all(
                      color: isSelected ? AppTheme.accentLime : Colors.transparent,
                      width: 1.8,
                    ),
                  ),
                  child: BluppAvatar(
                    state: widget.state,
                    size: 24,
                    showEditBadge: false,
                  ),
                ),
                const SizedBox(height: 3),
                Text(
                  'Profile',
                  maxLines: 1,
                  style: TextStyle(
                    color: isSelected
                        ? AppTheme.ink
                        : const Color(0xFF6B6B73),
                    fontSize: 10,
                    fontWeight: isSelected ? FontWeight.w700 : FontWeight.w500,
                    letterSpacing: -0.1,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildCenterAdd(BuildContext context) {
    return Expanded(
      child: Center(
        child: Tooltip(
          message: 'Add',
          child: MouseRegion(
            cursor: SystemMouseCursors.click,
            child: GestureDetector(
              key: const ValueKey('nav_add'),
              behavior: HitTestBehavior.opaque,
              onTap: () => _showQuickAdd(context),
              child: Container(
                width: 50,
                height: 50,
                decoration: BoxDecoration(
                  color: AppTheme.accentLime,
                  shape: BoxShape.circle,
                  boxShadow: [
                    BoxShadow(
                      color: AppTheme.accentLime.withValues(alpha: 0.28),
                      blurRadius: 14,
                      offset: const Offset(0, 4),
                    ),
                  ],
                ),
                child: Icon(
                  Icons.add_rounded,
                  color: AppTheme.textOnAccent,
                  size: 27,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }

  void _showQuickAdd(BuildContext context) {
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (sheetCtx) {
        void closeThen(VoidCallback action) {
          Navigator.pop(sheetCtx);
          Future<void>.microtask(action);
        }

        return Container(
          decoration: BoxDecoration(
            color: AppTheme.surface,
            borderRadius: const BorderRadius.vertical(top: Radius.circular(26)),
            border: Border.all(color: AppTheme.surfaceBorder),
          ),
          padding: EdgeInsets.fromLTRB(
            20,
            12,
            20,
            20 + MediaQuery.paddingOf(sheetCtx).bottom,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Center(
                child: Container(
                  width: 38,
                  height: 4,
                  decoration: BoxDecoration(
                    color: AppTheme.surfaceBorder,
                    borderRadius: BorderRadius.circular(2),
                  ),
                ),
              ),
              const SizedBox(height: 16),
              Text(
                'Add',
                style: TextStyle(
                  color: AppTheme.textPrimary,
                  fontSize: 20,
                  fontWeight: FontWeight.w700,
                  letterSpacing: -0.6,
                ),
              ),
              const SizedBox(height: 4),
              Text(
                'What would you like to do?',
                style: TextStyle(color: AppTheme.textMuted, fontSize: 12.5),
              ),
              const SizedBox(height: 14),
              _buildQuickAddTile(
                icon: Icons.add_card_rounded,
                iconColor: AppTheme.accentInk,
                title: 'Add expense or income',
                subtitle: 'Enter a transaction manually',
                isPrimary: true,
                onTap: () => closeThen(
                  () => AddTransactionModal.show(context, state: widget.state),
                ),
              ),
              const SizedBox(height: 8),
              _buildQuickAddTile(
                icon: Icons.bolt_rounded,
                iconColor: AppTheme.accentLavender,
                title: 'Quick-Log',
                subtitle: 'Describe it and let AI fill the details',
                onTap: () => closeThen(
                  () => showModalBottomSheet(
                    context: context,
                    isScrollControlled: true,
                    backgroundColor: Colors.transparent,
                    builder: (_) => AiQuickLogSheet(state: widget.state),
                  ),
                ),
              ),
              const SizedBox(height: 8),
              _buildQuickAddTile(
                icon: Icons.document_scanner_rounded,
                iconColor: AppTheme.textSecondary,
                title: 'Scan a receipt',
                subtitle: 'Read the amount, merchant and date',
                onTap: () => closeThen(
                  () => showModalBottomSheet(
                    context: context,
                    isScrollControlled: true,
                    backgroundColor: Colors.transparent,
                    builder: (_) => AiReceiptScannerSheet(state: widget.state),
                  ),
                ),
              ),
              const SizedBox(height: 8),
              _buildQuickAddTile(
                icon: Icons.psychology_alt_rounded,
                iconColor: AppTheme.accentLavender,
                title: 'Check a purchase',
                subtitle: 'See if it fits your budget before you buy',
                onTap: () => closeThen(
                  () => Navigator.of(context).push(
                    MaterialPageRoute(
                      builder: (_) => FomoScreen(state: widget.state),
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 8),
              _buildQuickAddTile(
                icon: Icons.content_paste_rounded,
                iconColor: AppTheme.textSecondary,
                title: 'Paste bank SMS',
                subtitle: 'Turn a copied notification into an expense',
                onTap: () async {
                  Navigator.pop(sheetCtx);
                  final parsed = await IosShortcutService.instance
                      .pasteFromClipboard(widget.state);
                  if (!context.mounted) return;
                  if (parsed != null) {
                    ShortcutTransactionSheet.show(
                      context: context,
                      parsed: parsed,
                      rawText:
                          "Copied: ${parsed.title} (RM ${parsed.amount.toStringAsFixed(2)})",
                      state: widget.state,
                      sourceLabel: 'Pasted Bank Notification',
                    );
                  } else {
                    ScaffoldMessenger.of(context).showSnackBar(
                      SnackBar(
                        content: const Text("Copy a bank SMS or receipt first."),
                        backgroundColor: AppTheme.surfaceLight,
                        behavior: SnackBarBehavior.floating,
                        shape: RoundedRectangleBorder(
                          borderRadius: BorderRadius.circular(12),
                        ),
                      ),
                    );
                  }
                },
              ),
            ],
          ),
        );
      },
    );
  }

  Widget _buildQuickAddTile({
    required IconData icon,
    required Color iconColor,
    required String title,
    required String subtitle,
    required VoidCallback onTap,
    bool isPrimary = false,
  }) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(16),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
        decoration: BoxDecoration(
          color: isPrimary ? AppTheme.accentTint : AppTheme.surfaceLight,
          borderRadius: BorderRadius.circular(16),
          border: Border.all(
            color: isPrimary
                ? AppTheme.accentBorder
                : AppTheme.surfaceBorder.withValues(alpha: 0.7),
          ),
        ),
        child: Row(
          children: [
            Container(
              width: 40,
              height: 40,
              decoration: BoxDecoration(
                color: iconColor.withValues(alpha: 0.14),
                shape: BoxShape.circle,
              ),
              child: Icon(icon, color: iconColor, size: 19),
            ),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 13.5,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    subtitle,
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
}