import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'models/finance_state.dart';
import 'theme/app_theme.dart';
import 'screens/home_screen.dart';
import 'screens/tracking_screen.dart';
import 'screens/analytics_screen.dart';
import 'screens/fomo_screen.dart';
import 'screens/calendar_screen.dart';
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
    // Height of the floating navbar: 56px content + top padding + bottom safe area
    final navbarHeight = 56.0 + bottomPadding.clamp(8.0, 40.0);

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
                  3 => FomoScreen(state: widget.state),
                  4 => CalendarScreen(state: widget.state),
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
                constraints: const BoxConstraints(maxWidth: 500),
                child: Container(
                  height: 62,
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(32),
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
                    height: 62,
                    padding: const EdgeInsets.symmetric(horizontal: 6),
                    decoration: BoxDecoration(
                      color: AppTheme.isDark
                          ? const Color(0xF5141418)
                          : const Color(0xF8FFFFFF),
                      borderRadius: BorderRadius.circular(32),
                      border: Border.all(
                        color: AppTheme.isDark
                            ? Colors.white.withValues(alpha: 0.08)
                            : Colors.black.withValues(alpha: 0.08),
                        width: 1.0,
                      ),
                    ),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceAround,
                      children: [
                        _buildNavItem(
                          index: 0,
                          icon: Icons.home_outlined,
                          activeIcon: Icons.home_rounded,
                          label: 'Home',
                        ),
                        _buildNavItem(
                          index: 1,
                          icon: Icons.receipt_long_outlined,
                          activeIcon: Icons.receipt_long_rounded,
                          label: 'Expenses',
                        ),
                        _buildNavItem(
                          index: 2,
                          icon: Icons.insights_outlined,
                          activeIcon: Icons.insights_rounded,
                          label: 'Analytics',
                        ),
                        _buildNavItem(
                          index: 3,
                          icon: Icons.auto_awesome_outlined,
                          activeIcon: Icons.auto_awesome_rounded,
                          label: 'FOMO AI',
                        ),
                        _buildNavItem(
                          index: 4,
                          icon: Icons.calendar_today_outlined,
                          activeIcon: Icons.calendar_month_rounded,
                          label: 'Calendar',
                        ),
                        _buildProfileNavItem(index: 5),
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
            child: Center(
              child: AnimatedContainer(
                duration: AppTheme.motionFast,
                curve: AppTheme.easeOut,
                width: 44,
                height: 44,
                decoration: BoxDecoration(
                  color: isSelected ? AppTheme.accentLime : Colors.transparent,
                  shape: BoxShape.circle,
                ),
                child: Icon(
                  isSelected ? activeIcon : icon,
                  size: 22,
                  color: isSelected
                      ? AppTheme.textOnAccent
                      : (AppTheme.isDark ? AppTheme.textMuted : const Color(0xFF64748B)),
                ),
              ),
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
            child: Center(
              child: AnimatedContainer(
                duration: AppTheme.motionFast,
                curve: AppTheme.easeOut,
                padding: const EdgeInsets.all(2.5),
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  border: Border.all(
                    color: isSelected ? AppTheme.accentLime : Colors.transparent,
                    width: 2.0,
                  ),
                ),
                child: BluppAvatar(
                  state: widget.state,
                  size: 26,
                  showEditBadge: false,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}