import 'dart:ui';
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
      statusBarBrightness: Brightness.dark,
      statusBarIconBrightness: Brightness.light,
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
    _isSplashVisible = widget.showSplash ?? false;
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
                : const Duration(milliseconds: 420),
            switchInCurve: const Cubic(0.16, 1.0, 0.3, 1.0),
            switchOutCurve: Curves.easeInCubic,
            transitionBuilder: (child, anim) => FadeTransition(
              opacity: anim,
              child: ScaleTransition(
                scale: Tween<double>(begin: 0.94, end: 1.0).animate(anim),
                child: child,
              ),
            ),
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
  int _tabDirection = 1;
  bool _isNavCompact = false;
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
      _tabDirection = index >= _currentTabIndex ? 1 : -1;
      _currentTabIndex = index;
      _isNavCompact = false;
      _loadedTabs.add(index);
    });
  }

  bool _onScrollNotification(ScrollNotification notification) {
    if (notification.metrics.axis != Axis.vertical) return false;
    final pixels = notification.metrics.pixels;
    if (notification is ScrollUpdateNotification) {
      final delta = notification.scrollDelta ?? 0;
      if (delta > 4 && pixels > 32 && !_isNavCompact) {
        setState(() => _isNavCompact = true);
      } else if ((delta < -4 || pixels <= 16) && _isNavCompact) {
        setState(() => _isNavCompact = false);
      }
    }
    return false;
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
          // Full-bleed tab content flowing behind the floating glass navbar
          NotificationListener<ScrollNotification>(
            onNotification: _onScrollNotification,
            child: AnimatedSwitcher(
              duration: MediaQuery.disableAnimationsOf(context)
                  ? Duration.zero
                  : const Duration(milliseconds: 340),
              switchInCurve: const Cubic(0.16, 1.0, 0.3, 1.0),
              switchOutCurve: Curves.easeInCubic,
              transitionBuilder: (child, animation) {
                final isIncoming = child.key == ValueKey(_currentTabIndex);
                final dx = (isIncoming ? 0.08 : -0.05) * _tabDirection;
                final slide = Tween<Offset>(
                  begin: Offset(dx, 0),
                  end: Offset.zero,
                ).animate(animation);
                return FadeTransition(
                  opacity: animation,
                  child: SlideTransition(
                    position: slide,
                    child: ScaleTransition(
                      scale: Tween<double>(begin: 0.95, end: 1.0).animate(animation),
                      child: child,
                    ),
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

          // Floating split-pill frosted iOS navbar (Safari-style: collapses away on scroll down, springs back on scroll up)
          Positioned(
            left: 20,
            right: 20,
            bottom: bottomPadding > 0 ? bottomPadding + 8 : 18,
            child: IgnorePointer(
              ignoring: _isNavCompact,
              child: Align(
                alignment: Alignment.bottomCenter,
                child: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: 420),
                  child: AnimatedSlide(
                    offset: _isNavCompact && !MediaQuery.disableAnimationsOf(context)
                        ? const Offset(0, 1.8)
                        : Offset.zero,
                    duration: MediaQuery.disableAnimationsOf(context) ? Duration.zero : const Duration(milliseconds: 260),
                    curve: const Cubic(0.22, 1.0, 0.36, 1.0),
                    child: AnimatedScale(
                      scale: _isNavCompact && !MediaQuery.disableAnimationsOf(context) ? 0.72 : 1.0,
                      duration: MediaQuery.disableAnimationsOf(context) ? Duration.zero : const Duration(milliseconds: 240),
                      curve: AppTheme.easeOut,
                      child: AnimatedOpacity(
                        opacity: _isNavCompact ? 0.0 : 1.0,
                        duration: MediaQuery.disableAnimationsOf(context) ? Duration.zero : const Duration(milliseconds: 180),
                        child: Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    // Left 3-tab frosted pill with animated sliding active capsule
                    Expanded(
                      child: Container(
                        height: 60,
                        decoration: BoxDecoration(
                          borderRadius: BorderRadius.circular(30),
                          boxShadow: [
                            BoxShadow(
                              color: Colors.black.withValues(
                                alpha: AppTheme.isDark ? 0.40 : 0.08,
                              ),
                              blurRadius: 24,
                              offset: const Offset(0, 8),
                            ),
                          ],
                        ),
                        child: ClipRRect(
                          borderRadius: BorderRadius.circular(30),
                          child: BackdropFilter(
                            filter: ImageFilter.blur(sigmaX: 24, sigmaY: 24),
                            child: Container(
                              padding: const EdgeInsets.all(5),
                              decoration: BoxDecoration(
                                color: const Color(0xA620140F),
                                borderRadius: BorderRadius.circular(30),
                                border: Border.all(
                                  color: Colors.white.withValues(alpha: 0.16),
                                  width: 1.0,
                                ),
                              ),
                              child: Stack(
                                children: [
                                  // Sliding warm-ivory active pill
                                  AnimatedOpacity(
                                    duration: MediaQuery.disableAnimationsOf(context)
                                        ? Duration.zero
                                        : AppTheme.motionFast,
                                    opacity: _currentTabIndex < 3 ? 1.0 : 0.0,
                                    child: AnimatedAlign(
                                      duration: MediaQuery.disableAnimationsOf(context)
                                          ? Duration.zero
                                          : const Duration(milliseconds: 280),
                                      curve: const Cubic(0.22, 1.0, 0.36, 1.0),
                                      alignment: _currentTabIndex == 0
                                          ? Alignment.centerLeft
                                          : _currentTabIndex == 1
                                              ? Alignment.center
                                              : Alignment.centerRight,
                                      child: FractionallySizedBox(
                                        widthFactor: 1 / 3,
                                        heightFactor: 1.0,
                                        child: Container(
                                          decoration: BoxDecoration(
                                            color: AppTheme.isDark
                                                ? AppTheme.cream
                                                : AppTheme.ink,
                                            borderRadius: BorderRadius.circular(25),
                                            boxShadow: [
                                              BoxShadow(
                                                color: AppTheme.accentLime.withValues(
                                                  alpha: AppTheme.isDark ? 0.22 : 0.10,
                                                ),
                                                blurRadius: 12,
                                                offset: const Offset(0, 2),
                                              ),
                                            ],
                                          ),
                                        ),
                                      ),
                                    ),
                                  ),
                                  Row(
                                    children: [
                                      _buildNavItem(
                                        index: 0,
                                        icon: Icons.grid_view_rounded,
                                        activeIcon: Icons.grid_view_rounded,
                                        label: 'Home',
                                      ),
                                      _buildNavItem(
                                        index: 1,
                                        icon: Icons.swap_vert_rounded,
                                        activeIcon: Icons.swap_vert_rounded,
                                        label: 'Transaction',
                                      ),
                                      _buildNavItem(
                                        index: 2,
                                        icon: Icons.pie_chart_rounded,
                                        activeIcon: Icons.pie_chart_rounded,
                                        label: 'Analytics',
                                      ),
                                    ],
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(width: 14),
                    // Detached circular frosted + button
                    _buildFloatingAddButton(context),
                  ],
                ),
                      ),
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
            child: Center(
              child: AnimatedScale(
                scale: isSelected ? 1.06 : 1.0,
                duration: AppTheme.motionFast,
                curve: AppTheme.easeOut,
                child: Icon(
                  isSelected ? activeIcon : icon,
                  size: 22,
                  color: isSelected
                      ? (AppTheme.isDark ? AppTheme.ink : AppTheme.cream)
                      : (AppTheme.isDark ? const Color(0xFF9E8C80) : const Color(0xFF6B5A50)),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildFloatingAddButton(BuildContext context) {
    return Tooltip(
      message: 'Add',
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        child: GestureDetector(
          key: const ValueKey('nav_add'),
          behavior: HitTestBehavior.opaque,
          onTap: () => _showQuickAdd(context),
          child: Container(
            width: 60,
            height: 60,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withValues(
                    alpha: AppTheme.isDark ? 0.40 : 0.08,
                  ),
                  blurRadius: 20,
                  offset: const Offset(0, 6),
                ),
              ],
            ),
            child: ClipOval(
              child: BackdropFilter(
                filter: ImageFilter.blur(sigmaX: 20, sigmaY: 20),
                child: Container(
                  decoration: BoxDecoration(
                    color: AppTheme.isDark ? AppTheme.cream : AppTheme.ink,
                    shape: BoxShape.circle,
                    border: Border.all(
                      color: AppTheme.accentLime.withValues(alpha: 0.35),
                      width: 1.2,
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: AppTheme.accentLime.withValues(alpha: 0.25),
                        blurRadius: 16,
                        spreadRadius: 1,
                      ),
                    ],
                  ),
                  child: Icon(
                    Icons.add_rounded,
                    color: AppTheme.isDark ? AppTheme.ink : AppTheme.cream,
                    size: 26,
                  ),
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