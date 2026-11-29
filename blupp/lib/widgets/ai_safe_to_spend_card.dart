import 'package:flutter/material.dart';
import '../models/finance_state.dart';
import '../theme/app_theme.dart';

class AiSafeToSpendCard extends StatelessWidget {
  final FinanceState state;

  const AiSafeToSpendCard({super.key, required this.state});

  void _showDiagnosticsSheet(BuildContext context) {
    final radar = state.aiSafeToSpendRadar;

    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (ctx) {
        return Container(
          height: MediaQuery.of(context).size.height * 0.78,
          decoration: BoxDecoration(
            color: AppTheme.surface,
            borderRadius: const BorderRadius.vertical(top: Radius.circular(28)),
            border: Border.all(color: AppTheme.surfaceBorder),
          ),
          child: Column(
            children: [
              // Header
              Container(
                padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 16),
                decoration: BoxDecoration(
                  border: Border(bottom: BorderSide(color: AppTheme.surfaceBorder)),
                ),
                child: Row(
                  children: [
                    Container(
                      padding: const EdgeInsets.all(8),
                      decoration: BoxDecoration(
                        color: radar.zoneColor.withValues(alpha: 0.15),
                        borderRadius: BorderRadius.circular(12),
                      ),
                      child: Icon(radar.zoneIcon, color: radar.zoneColor, size: 22),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Flexible(
                                child: Text(
                                  "AI Safe-to-Spend Diagnostics",
                                  style: TextStyle(
                                    color: AppTheme.textPrimary,
                                    fontSize: 16,
                                    fontWeight: FontWeight.w700,
                                  ),
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                ),
                              ),
                              const SizedBox(width: 8),
                              Container(
                                padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                                decoration: BoxDecoration(
                                  color: radar.zoneColor.withValues(alpha: 0.2),
                                  borderRadius: BorderRadius.circular(6),
                                ),
                                child: Text(
                                  radar.statusHeadline,
                                  style: TextStyle(color: radar.zoneColor, fontSize: 9, fontWeight: FontWeight.w700),
                                ),
                              ),
                            ],
                          ),
                          Text(
                            "Dynamic monthly runway & daily burn simulation",
                            style: TextStyle(color: AppTheme.textSecondary, fontSize: 12),
                          ),
                        ],
                      ),
                    ),
                    IconButton(
                      icon: Icon(Icons.close_rounded, color: AppTheme.textMuted),
                      onPressed: () => Navigator.pop(ctx),
                    ),
                  ],
                ),
              ),

              // Content
              Expanded(
                child: SingleChildScrollView(
                  padding: EdgeInsets.fromLTRB(20, 16, 20, 20 + MediaQuery.paddingOf(context).bottom),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      // Mathematical Formula Narrative Box
                      Container(
                        padding: const EdgeInsets.all(16),
                        decoration: BoxDecoration(
                          color: radar.zoneColor.withValues(alpha: 0.08),
                          borderRadius: BorderRadius.circular(16),
                          border: Border.all(color: radar.zoneColor.withValues(alpha: 0.25)),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              children: [
                                Icon(Icons.auto_awesome, size: 16, color: radar.zoneColor),
                                const SizedBox(width: 8),
                                Text(
                                  "AI Velocity Formula",
                                  style: TextStyle(color: radar.zoneColor, fontSize: 12, fontWeight: FontWeight.w700),
                                ),
                              ],
                            ),
                            const SizedBox(height: 8),
                            Text(
                              radar.statusAdvice,
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 13, height: 1.45),
                            ),
                          ],
                        ),
                      ),

                      const SizedBox(height: 20),

                      // Telemetry Metrics Grid
                      Text(
                        "Runway Telemetry Breakdown",
                        style: TextStyle(color: AppTheme.textPrimary, fontSize: 13, fontWeight: FontWeight.w700),
                      ),
                      const SizedBox(height: 10),

                      Row(
                        children: [
                          Expanded(
                            child: _buildTelemetryTile(
                              "Safe Daily Ceiling",
                              AppTheme.formatCurrency(radar.safeDailyAllowance),
                              "Target limit per day",
                              Icons.speed_rounded,
                              radar.zoneColor,
                            ),
                          ),
                          const SizedBox(width: 10),
                          Expanded(
                            child: _buildTelemetryTile(
                              "Spent Today",
                              AppTheme.formatCurrency(radar.spentToday),
                              radar.safeBufferRemainingToday >= 0
                                  ? "${AppTheme.formatCurrency(radar.safeBufferRemainingToday)} buffer left"
                                  : "Over by ${AppTheme.formatCurrency(radar.safeBufferRemainingToday.abs())}",
                              Icons.today_rounded,
                              radar.safeBufferRemainingToday >= 0 ? const Color(0xFF10B981) : const Color(0xFFEF4444),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: 10),

                      Row(
                        children: [
                          Expanded(
                            child: _buildTelemetryTile(
                              "Days Remaining",
                              "${radar.daysRemainingInMonth} Days",
                              "In current month cycle",
                              Icons.calendar_today_rounded,
                              const Color(0xFF38BDF8),
                            ),
                          ),
                          const SizedBox(width: 10),
                          Expanded(
                            child: _buildTelemetryTile(
                              "Locked Commitments",
                              AppTheme.formatCurrency(radar.upcomingCommittedSpending),
                              "Reserved for bills/rent",
                              Icons.lock_clock_rounded,
                              const Color(0xFFF59E0B),
                            ),
                          ),
                        ],
                      ),

                      const SizedBox(height: 20),

                      // Month-End Forecast Card
                      Container(
                        padding: const EdgeInsets.all(16),
                        decoration: BoxDecoration(
                          color: AppTheme.surfaceLight,
                          borderRadius: BorderRadius.circular(16),
                          border: Border.all(color: AppTheme.surfaceBorder),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              children: [
                                const Icon(Icons.insights_rounded, size: 16, color: Color(0xFF38BDF8)),
                                const SizedBox(width: 8),
                                const Text(
                                  "Month-End Liquidity Projection",
                                  style: TextStyle(color: Color(0xFF38BDF8), fontSize: 12, fontWeight: FontWeight.w700),
                                ),
                              ],
                            ),
                            const SizedBox(height: 8),
                            Text(
                              radar.projectedMonthEndSurplus >= 0
                                  ? "At current daily spending velocity, you are on track to close the month with a surplus of ~${AppTheme.formatCurrency(radar.projectedMonthEndSurplus)}."
                                  : "Warning: At current velocity, you are projected to face a month-end deficit of ${AppTheme.formatCurrency(radar.projectedMonthEndSurplus.abs())}. Consider pausing discretionary dining and shopping.",
                              style: TextStyle(color: AppTheme.textPrimary, fontSize: 13, height: 1.4),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        );
      },
    );
  }

  Widget _buildTelemetryTile(String title, String value, String subtitle, IconData icon, Color color) {
    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: AppTheme.surfaceLight,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: AppTheme.surfaceBorder),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(icon, size: 14, color: color),
              const SizedBox(width: 6),
              Expanded(
                child: Text(
                  title,
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 11),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            value,
            style: TextStyle(color: AppTheme.textPrimary, fontSize: 15, fontWeight: FontWeight.w800),
          ),
          const SizedBox(height: 2),
          Text(
            subtitle,
            style: TextStyle(color: color, fontSize: 10, fontWeight: FontWeight.w600),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final radar = state.aiSafeToSpendRadar;
    final progress = radar.safeDailyAllowance > 0
        ? (radar.spentToday / radar.safeDailyAllowance).clamp(0.0, 1.0)
        : 0.0;

    return InkWell(
      onTap: () => _showDiagnosticsSheet(context),
      borderRadius: BorderRadius.circular(AppTheme.radiusLg),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 16),
        decoration: AppTheme.cardDecoration(radius: AppTheme.radiusLg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Container(
                  width: 7,
                  height: 7,
                  decoration: BoxDecoration(
                    shape: BoxShape.circle,
                    color: radar.zoneColor,
                  ),
                ),
                const SizedBox(width: 8),
                Expanded(
                  child: Text(
                    "Safe to spend today",
                    style: TextStyle(
                      color: AppTheme.textSecondary,
                      fontSize: 12.5,
                      fontWeight: FontWeight.w500,
                    ),
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                Text(
                  radar.statusHeadline,
                  style: TextStyle(
                    color: radar.zoneColor,
                    fontSize: 12,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(width: 4),
                Icon(Icons.chevron_right_rounded, size: 16, color: AppTheme.textMuted),
              ],
            ),
            const SizedBox(height: 8),
            Row(
              crossAxisAlignment: CrossAxisAlignment.center,
              children: [
                Expanded(
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    alignment: Alignment.centerLeft,
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      crossAxisAlignment: CrossAxisAlignment.baseline,
                      textBaseline: TextBaseline.alphabetic,
                      children: [
                        Text(
                          AppTheme.formatCurrency(radar.safeDailyAllowance),
                          style: AppTheme.numeric(size: 24, weight: FontWeight.w700, letterSpacing: -0.6),
                        ),
                        const SizedBox(width: 6),
                        Text(
                          "/ day",
                          style: TextStyle(
                            color: AppTheme.textMuted,
                            fontSize: 13,
                            fontWeight: FontWeight.w500,
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(width: 10),
                Flexible(
                  child: Text(
                    radar.safeBufferRemainingToday >= 0
                        ? "${AppTheme.formatCurrency(radar.safeBufferRemainingToday)} left"
                        : "Over ${AppTheme.formatCurrency(radar.safeBufferRemainingToday.abs())}",
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: AppTheme.textSecondary,
                      fontSize: 12,
                      fontWeight: FontWeight.w500,
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 10),
            ClipRRect(
              borderRadius: BorderRadius.circular(999),
              child: LinearProgressIndicator(
                value: progress,
                minHeight: 4,
                backgroundColor: AppTheme.surfaceLight,
                valueColor: AlwaysStoppedAnimation<Color>(radar.zoneColor),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
