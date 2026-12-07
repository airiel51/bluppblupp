import 'package:flutter/material.dart';
import '../theme/app_theme.dart';
import 'blupp_states.dart';

/// Shared surface used by every tab. One border, one radius, one shadow.
class BluppCard extends StatelessWidget {
  final Widget child;
  final EdgeInsetsGeometry padding;
  final EdgeInsetsGeometry? margin;
  final VoidCallback? onTap;
  final Color? tint;
  final Color? borderColor;
  final Gradient? gradient;
  final double radius;

  const BluppCard({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(18),
    this.margin,
    this.onTap,
    this.tint,
    this.borderColor,
    this.gradient,
    this.radius = AppTheme.radiusMd,
  });

  @override
  Widget build(BuildContext context) {
    return InteractiveCard(
      onTap: onTap,
      padding: padding,
      margin: margin,
      radius: radius,
      decoration: AppTheme.cardDecoration(
        radius: radius,
        color: tint,
        borderColor: borderColor,
        gradient: gradient,
      ),
      child: child,
    );
  }
}

/// Section heading with optional supporting line and trailing action.
class BluppSectionHeader extends StatelessWidget {
  final String title;
  final String? subtitle;
  final Widget? trailing;
  final EdgeInsetsGeometry padding;

  const BluppSectionHeader({
    super.key,
    required this.title,
    this.subtitle,
    this.trailing,
    this.padding = const EdgeInsets.only(bottom: 12),
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: padding,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 17,
                    fontWeight: FontWeight.w700,
                    letterSpacing: -0.4,
                  ),
                ),
                if (subtitle != null) ...[
                  const SizedBox(height: 3),
                  Text(
                    subtitle!,
                    style: TextStyle(
                      color: AppTheme.textMuted,
                      fontSize: 12.5,
                      height: 1.35,
                    ),
                  ),
                ],
              ],
            ),
          ),
          ?trailing,
        ],
      ),
    );
  }
}

/// Compact status pill.
class BluppPill extends StatelessWidget {
  final String label;
  final IconData? icon;
  final Color color;
  final bool filled;

  const BluppPill({
    super.key,
    required this.label,
    this.icon,
    this.color = AppTheme.primaryTeal,
    this.filled = true,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: filled ? color.withValues(alpha: AppTheme.isDark ? 0.16 : 0.10) : Colors.transparent,
        borderRadius: BorderRadius.circular(AppTheme.radiusPill),
        border: Border.all(color: color.withValues(alpha: 0.24)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (icon != null) ...[
            Icon(icon, size: 12, color: color),
            const SizedBox(width: 4),
          ],
          Text(
            label,
            style: TextStyle(
              color: color,
              fontSize: 11,
              fontWeight: FontWeight.w600,
              letterSpacing: 0.1,
            ),
          ),
        ],
      ),
    );
  }
}

/// Rounded icon tile with an accent tint.
class BluppIconTile extends StatelessWidget {
  final IconData icon;
  final Color color;
  final double size;
  final double iconSize;
  final double radius;

  const BluppIconTile({
    super.key,
    required this.icon,
    this.color = AppTheme.primaryTeal,
    this.size = 40,
    this.iconSize = 19,
    this.radius = 12,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: color.withValues(alpha: AppTheme.isDark ? 0.16 : 0.12),
        borderRadius: BorderRadius.circular(radius),
        border: Border.all(color: color.withValues(alpha: 0.20)),
      ),
      child: Icon(icon, size: iconSize, color: color),
    );
  }
}

/// Thin progress track that matches the design system.
class BluppProgressBar extends StatelessWidget {
  final double value;
  final Color color;
  final double height;

  const BluppProgressBar({
    super.key,
    required this.value,
    this.color = AppTheme.primaryTeal,
    this.height = 6,
  });

  @override
  Widget build(BuildContext context) {
    final clamped = value.isFinite ? value.clamp(0.0, 1.0) : 0.0;
    return ClipRRect(
      borderRadius: BorderRadius.circular(AppTheme.radiusPill),
      child: TweenAnimationBuilder<double>(
        tween: Tween(begin: 0, end: clamped),
        duration: AppTheme.motionSlow,
        curve: AppTheme.easeOut,
        builder: (context, animValue, _) => LinearProgressIndicator(
          value: animValue,
          minHeight: height,
          backgroundColor: AppTheme.surfaceLight,
          valueColor: AlwaysStoppedAnimation(color),
        ),
      ),
    );
  }
}

/// Animated pill segmented control, matched to bluppui.jpeg filter pills
/// (acid lime active fill with dark ink, matte dark inactive pills).
class BluppSegmentedTabs extends StatelessWidget {
  final List<String> labels;
  final int selectedIndex;
  final ValueChanged<int> onChanged;
  final EdgeInsetsGeometry padding;
  final bool scrollable;

  const BluppSegmentedTabs({
    super.key,
    required this.labels,
    required this.selectedIndex,
    required this.onChanged,
    this.padding = EdgeInsets.zero,
    this.scrollable = false,
  });

  Widget _buildPill(int index) {
    final selected = index == selectedIndex;
    return Semantics(
      button: true,
      selected: selected,
      label: labels[index],
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () => onChanged(index),
        child: AnimatedContainer(
          duration: AppTheme.motionBase,
          curve: AppTheme.easeOut,
          padding: EdgeInsets.symmetric(
            vertical: 10,
            horizontal: scrollable ? 16 : 8,
          ),
          decoration: BoxDecoration(
            color: selected ? AppTheme.accentLime : AppTheme.surfaceLight,
            borderRadius: BorderRadius.circular(AppTheme.radiusPill),
            border: Border.all(
              color: selected
                  ? AppTheme.accentLime
                  : AppTheme.surfaceBorder.withValues(alpha: 0.7),
            ),
          ),
          child: Text(
            labels[index],
            textAlign: TextAlign.center,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: selected ? AppTheme.textOnAccent : AppTheme.textSecondary,
              fontSize: 12.5,
              fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
            ),
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    if (scrollable) {
      return Padding(
        padding: padding,
        child: SingleChildScrollView(
          scrollDirection: Axis.horizontal,
          physics: const BouncingScrollPhysics(),
          child: Row(
            children: List.generate(labels.length, (index) {
              return Padding(
                padding: EdgeInsets.only(right: index == labels.length - 1 ? 0 : 8),
                child: _buildPill(index),
              );
            }),
          ),
        ),
      );
    }

    return Padding(
      padding: padding,
      child: Row(
        children: List.generate(labels.length, (index) {
          return Expanded(
            child: Padding(
              padding: EdgeInsets.only(right: index == labels.length - 1 ? 0 : 8),
              child: _buildPill(index),
            ),
          );
        }),
      ),
    );
  }
}

/// Currency readout with dimmed fractional digits (e.g. RM 12,345 in bright ink + .00 muted).
class BluppAmountText extends StatelessWidget {
  final String formatted;
  final double size;
  final FontWeight weight;
  final Color? color;
  final Color? decimalColor;
  final double letterSpacing;

  const BluppAmountText({
    super.key,
    required this.formatted,
    this.size = 36,
    this.weight = FontWeight.w800,
    this.color,
    this.decimalColor,
    this.letterSpacing = -1.2,
  });

  @override
  Widget build(BuildContext context) {
    final primary = color ?? AppTheme.textPrimary;
    final muted = decimalColor ?? primary.withValues(alpha: 0.45);
    final dotIndex = formatted.lastIndexOf('.');
    if (dotIndex == -1 || dotIndex == formatted.length - 1) {
      return Text(
        formatted,
        style: AppTheme.numeric(
          size: size,
          weight: weight,
          color: primary,
          letterSpacing: letterSpacing,
        ),
      );
    }
    final whole = formatted.substring(0, dotIndex);
    final frac = formatted.substring(dotIndex);
    return Text.rich(
      TextSpan(
        children: [
          TextSpan(
            text: whole,
            style: AppTheme.numeric(
              size: size,
              weight: weight,
              color: primary,
              letterSpacing: letterSpacing,
            ),
          ),
          TextSpan(
            text: frac,
            style: AppTheme.numeric(
              size: size * 0.72,
              weight: FontWeight.w600,
              color: muted,
              letterSpacing: letterSpacing * 0.5,
            ),
          ),
        ],
      ),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
    );
  }
}

/// Consistent modal header: grabber, title, subtitle, close.
class BluppSheetHeader extends StatelessWidget {
  final String title;
  final String? subtitle;
  final Widget? trailing;

  const BluppSheetHeader({
    super.key,
    required this.title,
    this.subtitle,
    this.trailing,
  });

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Container(
          width: 36,
          height: 4,
          margin: const EdgeInsets.only(top: 10, bottom: 16),
          decoration: BoxDecoration(
            color: AppTheme.surfaceBorder,
            borderRadius: BorderRadius.circular(AppTheme.radiusPill),
          ),
        ),
        Row(
          children: [
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    title,
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 20,
                      fontWeight: FontWeight.w700,
                      letterSpacing: -0.6,
                    ),
                  ),
                  if (subtitle != null) ...[
                    const SizedBox(height: 4),
                    Text(
                      subtitle!,
                      style: TextStyle(color: AppTheme.textMuted, fontSize: 12.5),
                    ),
                  ],
                ],
              ),
            ),
            ?trailing,
          ],
        ),
        const SizedBox(height: 18),
      ],
    );
  }
}

/// Key–value row for detail lists.
class BluppKeyValue extends StatelessWidget {
  final String label;
  final String value;
  final Color? valueColor;

  const BluppKeyValue({
    super.key,
    required this.label,
    required this.value,
    this.valueColor,
  });

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Row(
        children: [
          Expanded(
            child: Text(label, style: TextStyle(color: AppTheme.textMuted, fontSize: 12.5)),
          ),
          Text(
            value,
            style: TextStyle(
              color: valueColor ?? AppTheme.textPrimary,
              fontSize: 13,
              fontWeight: FontWeight.w600,
            ),
          ),
        ],
      ),
    );
  }
}
