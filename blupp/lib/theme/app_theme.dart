import 'package:flutter/cupertino.dart' show CupertinoPageTransitionsBuilder;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:google_fonts/google_fonts.dart';
import '../models/currency_model.dart';

/// Blupp design system.
///
/// Warm espresso neutrals, amber data accent and cream surfaces with dark
/// brown ink, pill controls, large radius cards and serif display numerals.
class AppTheme {
  // Global Theme Mode State (Editorial dark-espresso + warm ivory)
  static bool isDark = true;
  static String activeCurrencyCode = 'MYR';

  // ─── Layout tokens ────────────────────────────────────────────────
  static const double pagePadding = 20.0;
  static const double gapXs = 6.0;
  static const double gapSm = 10.0;
  static const double gapMd = 16.0;
  static const double gapLg = 24.0;
  static const double gapXl = 32.0;

  static const double radiusSm = 12.0;
  static const double radiusMd = 18.0;
  static const double radiusLg = 22.0;
  static const double radiusXl = 28.0;
  static const double radiusPill = 999.0;

  // ─── Motion tokens (Emil: fast, decelerating, interruptible) ─────
  static const Duration motionFast = Duration(milliseconds: 140);
  static const Duration motionBase = Duration(milliseconds: 200);
  static const Duration motionSlow = Duration(milliseconds: 260);
  static const Curve easeOut = Cubic(0.23, 1, 0.32, 1);
  static const Curve easeInOut = Cubic(0.77, 0, 0.175, 1);

  // ─── Editorial dark espresso / warm ivory / burnt copper palette ──
  static Color get background => isDark ? const Color(0xFF140C08) : const Color(0xFFF5F1EB);
  static Color get surface => isDark ? const Color(0xFF211510) : const Color(0xFFFFFFFF);
  static Color get surfaceLight => isDark ? const Color(0xFF2C1D16) : const Color(0xFFEAE4DB);
  static Color get surfaceElevated => isDark ? const Color(0xFF36241B) : const Color(0xFFFFFFFF);
  static Color get surfaceBorder => isDark ? const Color(0xFF3B281E) : const Color(0xFFDDD4C7);

  // ─── Accent: burnt copper + rose terracotta ───────────────────────
  static const Color accentLime = Color(0xFFE58545);
  static const Color accentLavender = Color(0xFFC87860);
  static const Color primaryTeal = accentLime;
  static const Color primaryTealGlow = Color(0x33E58545);
  static const Color primaryBright = Color(0xFFF4A86A);
  static const Color primaryDeep = Color(0xFFB85B27);

  // Reference editorial tokens
  static const Color leatherDark = Color(0xFF1E130E);
  static const Color leatherMid = Color(0xFF2D1E17);
  static const Color champagne = Color(0xFFE8C9A8);
  static const Color charcoalActive = Color(0xFF1A110C);
  static const Color iosGreen = Color(0xFFE58545);
  static const Color iosBlue = Color(0xFFC87860);

  // Warm ivory surfaces & deep espresso ink
  static const Color cream = Color(0xFFF5F1EB);
  static const Color creamSoft = Color(0xFFEAE4DB);
  static const Color ink = Color(0xFF1A110C);

  // ─── Functional & semantic colours ────────────────────────────────
  static const Color secondaryCyan = accentLavender;
  static const Color expenseCoral = Color(0xFFE06652);
  static const Color incomeMint = Color(0xFFE58545);
  static const Color warningAmber = Color(0xFFF0A24B);
  static const Color infoBlue = accentLavender;
  static const Color fomoPurple = accentLavender;
  static const Color fomoPurpleGlow = Color(0x26C87860);

  // Semantic color getters for unified design system
  static Color get success => isDark ? const Color(0xFFF0A24B) : const Color(0xFFB85B27);
  static Color get danger => expenseCoral;
  static Color get warning => warningAmber;
  static Color get info => accentLavender;

  /// Legible accent ink on current theme surface.
  static Color get accentInk => isDark ? const Color(0xFFF4A86A) : const Color(0xFFB85B27);

  // Accent surface tints (used by pills, icon tiles, hero cards)
  static Color get accentTint => accentLime.withValues(alpha: isDark ? 0.18 : 0.14);
  static Color get accentBorder => accentLime.withValues(alpha: isDark ? 0.32 : 0.28);
  static Color tint(Color color, {double alpha = 0.12}) => color.withValues(alpha: alpha);

  // ─── Text: three clean editorial levels ───────────────────────────
  static Color get textPrimary => isDark ? const Color(0xFFF5F1EB) : const Color(0xFF1A110C);
  static Color get textSecondary => isDark ? const Color(0xFFB5A59A) : const Color(0xFF6B5A50);
  static Color get textMuted => isDark ? const Color(0xFF7E6E64) : const Color(0xFF958479);
  static Color get textOnAccent => ink;

  // ─── Cards (tonal surface contrast, borderless by default) ───────
  static BoxDecoration cardDecoration({
    Color? borderColor,
    Gradient? gradient,
    double radius = radiusMd,
    Color? color,
  }) {
    return BoxDecoration(
      color: gradient == null ? (color ?? surface) : null,
      gradient: gradient,
      borderRadius: BorderRadius.circular(radius),
      border: borderColor != null
          ? Border.all(color: borderColor, width: 1.0)
          : (isDark ? null : Border.all(color: surfaceBorder.withValues(alpha: 0.7), width: 0.8)),
      boxShadow: isDark
          ? null
          : [
              BoxShadow(
                color: const Color(0xFF111113).withValues(alpha: 0.03),
                blurRadius: 14,
                offset: const Offset(0, 4),
              ),
            ],
    );
  }

  /// Elevated flat card: same language, slightly brighter background.
  static BoxDecoration glowCard({
    required Color glowColor,
    double radius = radiusMd,
  }) {
    return BoxDecoration(
      color: surface,
      borderRadius: BorderRadius.circular(radius),
      border: Border.all(
        color: glowColor.withValues(alpha: isDark ? 0.26 : 0.22),
        width: 1.0,
      ),
    );
  }

  /// Signature hero gradient. Accent bloom over dark charcoal.
  static LinearGradient heroGradient({Color accent = primaryTeal}) {
    if (isDark) {
      return LinearGradient(
        begin: Alignment.topLeft,
        end: Alignment.bottomRight,
        colors: [
          Color.alphaBlend(accent.withValues(alpha: 0.24), const Color(0xFF1A1A1E)),
          Color.alphaBlend(accent.withValues(alpha: 0.08), const Color(0xFF141418)),
          const Color(0xFF111114),
        ],
      );
    }
    return LinearGradient(
      begin: Alignment.topLeft,
      end: Alignment.bottomRight,
      colors: [
        Color.alphaBlend(accent.withValues(alpha: 0.16), const Color(0xFFFFFFFF)),
        Color.alphaBlend(accent.withValues(alpha: 0.05), const Color(0xFFFFFFFF)),
        const Color(0xFFFFFFFF),
      ],
    );
  }

  // ─── Typography (Playfair Display numerals + Plus Jakarta Sans UI) ─
  // Cache resolved font families once to avoid GoogleFonts lookup on every build.
  static final String? _sansFamily = GoogleFonts.plusJakartaSans().fontFamily;
  static final String? _serifFamily = GoogleFonts.playfairDisplay().fontFamily;

  static TextStyle serifDisplay({
    double size = 34,
    FontWeight weight = FontWeight.w700,
    Color? color,
    double letterSpacing = -0.8,
  }) {
    return TextStyle(
      fontFamily: _serifFamily,
      fontSize: size,
      fontWeight: weight,
      letterSpacing: letterSpacing,
      color: color ?? textPrimary,
      fontFeatures: const [FontFeature.tabularFigures()],
    );
  }

  static TextStyle numeric({
    double size = 32,
    FontWeight weight = FontWeight.w700,
    Color? color,
    double letterSpacing = -0.8,
  }) {
    final useSerif = size >= 22;
    return TextStyle(
      fontFamily: useSerif ? _serifFamily : _sansFamily,
      fontSize: size,
      fontWeight: useSerif ? FontWeight.w700 : weight,
      letterSpacing: letterSpacing,
      color: color ?? textPrimary,
      fontFeatures: const [FontFeature.tabularFigures()],
    );
  }

  static TextTheme _buildTextTheme(Brightness brightness) {
    final baseColor = brightness == Brightness.dark ? const Color(0xFFF5F1EB) : const Color(0xFF1A110C);
    final secondaryColor = brightness == Brightness.dark ? const Color(0xFFB5A59A) : const Color(0xFF6B5A50);
    final mutedColor = brightness == Brightness.dark ? const Color(0xFF7E6E64) : const Color(0xFF958479);

    return TextTheme(
      displayLarge: GoogleFonts.plusJakartaSans(
        fontSize: 34,
        fontWeight: FontWeight.w800,
        letterSpacing: -1.4,
        height: 1.05,
        color: baseColor,
      ),
      displayMedium: GoogleFonts.plusJakartaSans(
        fontSize: 28,
        fontWeight: FontWeight.w700,
        letterSpacing: -1.0,
        height: 1.08,
        color: baseColor,
      ),
      titleLarge: GoogleFonts.plusJakartaSans(
        fontSize: 21,
        fontWeight: FontWeight.w700,
        letterSpacing: -0.6,
        color: baseColor,
      ),
      titleMedium: GoogleFonts.plusJakartaSans(
        fontSize: 16,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.2,
        color: baseColor,
      ),
      titleSmall: GoogleFonts.plusJakartaSans(
        fontSize: 14,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.1,
        color: baseColor,
      ),
      bodyLarge: GoogleFonts.plusJakartaSans(
        fontSize: 15,
        fontWeight: FontWeight.w400,
        letterSpacing: -0.1,
        height: 1.4,
        color: baseColor,
      ),
      bodyMedium: GoogleFonts.plusJakartaSans(
        fontSize: 13.5,
        fontWeight: FontWeight.w400,
        letterSpacing: 0,
        height: 1.4,
        color: secondaryColor,
      ),
      bodySmall: GoogleFonts.plusJakartaSans(
        fontSize: 12,
        fontWeight: FontWeight.w400,
        letterSpacing: 0.1,
        color: mutedColor,
      ),
      labelLarge: GoogleFonts.plusJakartaSans(
        fontSize: 14,
        fontWeight: FontWeight.w600,
        letterSpacing: -0.1,
        color: baseColor,
      ),
      labelMedium: GoogleFonts.plusJakartaSans(
        fontSize: 12,
        fontWeight: FontWeight.w600,
        letterSpacing: 0.1,
        color: secondaryColor,
      ),
      labelSmall: GoogleFonts.plusJakartaSans(
        fontSize: 11,
        fontWeight: FontWeight.w600,
        letterSpacing: 0.4,
        color: secondaryColor,
      ),
    );
  }

  static OutlineInputBorder _inputBorder(Color color, {double width = 1}) {
    return OutlineInputBorder(
      borderRadius: BorderRadius.circular(radiusMd),
      borderSide: BorderSide(color: color, width: width),
    );
  }

  static ThemeData _baseTheme({
    required Brightness brightness,
    required Color scaffold,
    required Color surfaceColor,
    required Color onSurface,
  }) {
    final scheme = ColorScheme(
      brightness: brightness,
      primary: primaryTeal,
      onPrimary: textOnAccent,
      primaryContainer: primaryTeal.withValues(alpha: 0.16),
      onPrimaryContainer: primaryTeal,
      secondary: secondaryCyan,
      onSecondary: const Color(0xFF06222A),
      surface: surfaceColor,
      onSurface: onSurface,
      error: expenseCoral,
      onError: const Color(0xFF2A0808),
      outline: surfaceBorder,
      outlineVariant: surfaceBorder.withValues(alpha: 0.6),
      surfaceContainerHighest: surfaceLight,
      surfaceContainerHigh: surfaceElevated,
    );

    final textTheme = _buildTextTheme(brightness);
    final mutedColor = secondaryColorFor(brightness);

    return ThemeData(
      useMaterial3: true,
      brightness: brightness,
      scaffoldBackgroundColor: scaffold,
      canvasColor: scaffold,
      textTheme: textTheme,
      colorScheme: scheme,
      splashFactory: NoSplash.splashFactory,
      highlightColor: Colors.white.withValues(alpha: brightness == Brightness.dark ? 0.05 : 0.04),
      pageTransitionsTheme: const PageTransitionsTheme(
        builders: {
          TargetPlatform.iOS: CupertinoPageTransitionsBuilder(),
          TargetPlatform.macOS: CupertinoPageTransitionsBuilder(),
          TargetPlatform.android: CupertinoPageTransitionsBuilder(),
          TargetPlatform.windows: CupertinoPageTransitionsBuilder(),
          TargetPlatform.linux: CupertinoPageTransitionsBuilder(),
          TargetPlatform.fuchsia: CupertinoPageTransitionsBuilder(),
        },
      ),
      visualDensity: VisualDensity.standard,
      dividerColor: surfaceBorder,
      dividerTheme: DividerThemeData(
        color: surfaceBorder.withValues(alpha: 0.7),
        thickness: 1,
        space: 1,
      ),
      appBarTheme: AppBarTheme(
        backgroundColor: scaffold,
        foregroundColor: onSurface,
        elevation: 0,
        scrolledUnderElevation: 0,
        surfaceTintColor: Colors.transparent,
        centerTitle: false,
        titleSpacing: pagePadding,
        systemOverlayStyle: SystemUiOverlayStyle(
          statusBarColor: Colors.transparent,
          statusBarBrightness: brightness == Brightness.dark ? Brightness.dark : Brightness.light,
          statusBarIconBrightness: brightness == Brightness.dark ? Brightness.light : Brightness.dark,
        ),
        titleTextStyle: GoogleFonts.plusJakartaSans(
          color: onSurface,
          fontSize: 24,
          fontWeight: FontWeight.w700,
          letterSpacing: -0.8,
        ),
      ),
      bottomNavigationBarTheme: BottomNavigationBarThemeData(
        backgroundColor: surfaceColor,
        selectedItemColor: primaryTeal,
        unselectedItemColor: mutedColor,
        type: BottomNavigationBarType.fixed,
        elevation: 0,
        showUnselectedLabels: true,
      ),
      cardTheme: CardThemeData(
        color: surfaceColor,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(radiusMd),
          side: BorderSide(color: surfaceBorder),
        ),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          backgroundColor: cream,
          foregroundColor: ink,
          disabledBackgroundColor: cream.withValues(alpha: 0.3),
          disabledForegroundColor: ink.withValues(alpha: 0.5),
          minimumSize: const Size(0, 48),
          padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 12),
          textStyle: GoogleFonts.plusJakartaSans(fontSize: 14, fontWeight: FontWeight.w600),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusMd)),
        ).copyWith(
          overlayColor: WidgetStatePropertyAll(Colors.black.withValues(alpha: 0.08)),
          elevation: const WidgetStatePropertyAll(0),
        ),
      ),
      elevatedButtonTheme: ElevatedButtonThemeData(
        style: ElevatedButton.styleFrom(
          backgroundColor: surfaceLight,
          foregroundColor: onSurface,
          elevation: 0,
          minimumSize: const Size(0, 46),
          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
          textStyle: GoogleFonts.plusJakartaSans(fontSize: 14, fontWeight: FontWeight.w600),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusMd)),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          foregroundColor: onSurface,
          side: BorderSide(color: surfaceBorder),
          minimumSize: const Size(0, 46),
          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
          textStyle: GoogleFonts.plusJakartaSans(fontSize: 14, fontWeight: FontWeight.w600),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusMd)),
        ),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
          foregroundColor: primaryTeal,
          textStyle: GoogleFonts.plusJakartaSans(fontSize: 13.5, fontWeight: FontWeight.w600),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusSm)),
        ),
      ),
      iconButtonTheme: IconButtonThemeData(
        style: IconButton.styleFrom(
          foregroundColor: secondaryColorFor(brightness),
          highlightColor: surfaceLight,
        ),
      ),
      floatingActionButtonTheme: FloatingActionButtonThemeData(
        backgroundColor: cream,
        foregroundColor: ink,
        elevation: 0,
        focusElevation: 0,
        hoverElevation: 0,
        highlightElevation: 0,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusPill)),
        extendedTextStyle: GoogleFonts.plusJakartaSans(fontSize: 14, fontWeight: FontWeight.w700),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: surfaceLight,
        isDense: true,
        contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
        hintStyle: textTheme.bodyMedium?.copyWith(color: mutedColor),
        labelStyle: textTheme.bodyMedium?.copyWith(color: secondaryColorFor(brightness)),
        prefixIconColor: mutedColor,
        suffixIconColor: mutedColor,
        border: _inputBorder(surfaceBorder),
        enabledBorder: _inputBorder(surfaceBorder),
        focusedBorder: _inputBorder(primaryTeal, width: 1.5),
        errorBorder: _inputBorder(expenseCoral),
        focusedErrorBorder: _inputBorder(expenseCoral, width: 1.5),
        floatingLabelStyle: GoogleFonts.plusJakartaSans(fontSize: 12.5, fontWeight: FontWeight.w600, color: primaryTeal),
      ),
      chipTheme: ChipThemeData(
        backgroundColor: surfaceLight,
        selectedColor: primaryTeal.withValues(alpha: 0.16),
        disabledColor: surfaceLight,
        labelStyle: GoogleFonts.plusJakartaSans(fontSize: 12.5, fontWeight: FontWeight.w500, color: onSurface),
        secondaryLabelStyle: GoogleFonts.plusJakartaSans(fontSize: 12.5, fontWeight: FontWeight.w600, color: primaryTeal),
        side: BorderSide(color: surfaceBorder.withValues(alpha: 0.8)),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusPill)),
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
        showCheckmark: false,
      ),
      tabBarTheme: TabBarThemeData(
        dividerColor: Colors.transparent,
        labelColor: onSurface,
        unselectedLabelColor: mutedColor,
        indicatorSize: TabBarIndicatorSize.tab,
        labelStyle: GoogleFonts.plusJakartaSans(fontSize: 12.5, fontWeight: FontWeight.w600),
        unselectedLabelStyle: GoogleFonts.plusJakartaSans(fontSize: 12.5, fontWeight: FontWeight.w500),
      ),
      bottomSheetTheme: BottomSheetThemeData(
        backgroundColor: surfaceColor,
        surfaceTintColor: Colors.transparent,
        modalBackgroundColor: surfaceColor,
        modalBarrierColor: Colors.black.withValues(alpha: brightness == Brightness.dark ? 0.65 : 0.38),
        showDragHandle: false,
        shape: const RoundedRectangleBorder(
          borderRadius: BorderRadius.vertical(top: Radius.circular(radiusXl)),
        ),
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: surfaceColor,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusLg)),
        titleTextStyle: GoogleFonts.plusJakartaSans(fontSize: 18, fontWeight: FontWeight.w700, color: onSurface, letterSpacing: -0.4),
        contentTextStyle: GoogleFonts.plusJakartaSans(fontSize: 14, color: secondaryColorFor(brightness), height: 1.45),
      ),
      snackBarTheme: SnackBarThemeData(
        backgroundColor: brightness == Brightness.dark ? const Color(0xFF242429) : const Color(0xFF111113),
        contentTextStyle: GoogleFonts.plusJakartaSans(fontSize: 13, fontWeight: FontWeight.w500, color: Colors.white),
        actionTextColor: primaryBright,
        behavior: SnackBarBehavior.floating,
        elevation: 0,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusSm)),
      ),
      tooltipTheme: TooltipThemeData(
        decoration: BoxDecoration(
          color: brightness == Brightness.dark ? const Color(0xFF2A2A2F) : const Color(0xFF1B1B1F),
          borderRadius: BorderRadius.circular(8),
        ),
        textStyle: GoogleFonts.plusJakartaSans(fontSize: 11.5, fontWeight: FontWeight.w500, color: Colors.white),
        waitDuration: const Duration(milliseconds: 350),
      ),
      progressIndicatorTheme: ProgressIndicatorThemeData(
        color: primaryTeal,
        linearTrackColor: surfaceLight,
        circularTrackColor: surfaceLight,
        linearMinHeight: 6,
      ),
      switchTheme: SwitchThemeData(
        thumbColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected) ? Colors.white : mutedColor,
        ),
        trackColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? primaryTeal
              : surfaceLight,
        ),
        trackOutlineColor: WidgetStatePropertyAll(surfaceBorder),
      ),
      listTileTheme: ListTileThemeData(
        iconColor: secondaryColorFor(brightness),
        textColor: onSurface,
        contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 2),
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(radiusSm)),
      ),
      popupMenuTheme: PopupMenuThemeData(
        color: surfaceElevatedFor(brightness),
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(radiusMd),
          side: BorderSide(color: surfaceBorder),
        ),
        textStyle: GoogleFonts.plusJakartaSans(fontSize: 13.5, fontWeight: FontWeight.w500, color: onSurface),
      ),
    );
  }

  static final ThemeData darkTheme = _baseTheme(
        brightness: Brightness.dark,
        scaffold: const Color(0xFF140C08),
        surfaceColor: const Color(0xFF211510),
        onSurface: const Color(0xFFF5F1EB),
      );

  static final ThemeData lightTheme = _baseTheme(
        brightness: Brightness.light,
        scaffold: const Color(0xFFF5F1EB),
        surfaceColor: const Color(0xFFFFFFFF),
        onSurface: const Color(0xFF1A110C),
      );

  // Helpers used while building the themes (theme getters are static state,
  // so brightness cannot be derived from AppTheme.isDark at build time).
  static Color secondaryColorFor(Brightness b) =>
      b == Brightness.dark ? const Color(0xFFA1A1AC) : const Color(0xFF5A5A66);

  static Color surfaceElevatedFor(Brightness b) =>
      b == Brightness.dark ? const Color(0xFF27272E) : const Color(0xFFFFFFFF);

  // Backward compatibility getter
  static ThemeData get themeData => isDark ? darkTheme : lightTheme;

  // Currency Formatter Helper (Dynamic multi-currency support)
  static String formatCurrency(double amount, {String? currencyCode}) {
    final code = currencyCode ?? activeCurrencyCode;
    return CurrencyManager.format(amount, code);
  }
}
