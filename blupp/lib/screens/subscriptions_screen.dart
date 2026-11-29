import 'package:flutter/material.dart';
import '../models/finance_state.dart';
import '../theme/app_theme.dart';
import '../widgets/blupp_states.dart';
import '../widgets/blupp_ui.dart';

/// Monthly subscriptions & recurring bills.
class SubscriptionsScreen extends StatelessWidget {
  final FinanceState state;

  const SubscriptionsScreen({super.key, required this.state});

  static Future<void> show(BuildContext context, FinanceState state) {
    return Navigator.of(context).push(
      PageRouteBuilder(
        transitionDuration: const Duration(milliseconds: 260),
        reverseTransitionDuration: const Duration(milliseconds: 200),
        pageBuilder: (_, _, _) => SubscriptionsScreen(state: state),
        transitionsBuilder: (_, animation, _, child) {
          final curved = CurvedAnimation(parent: animation, curve: Curves.easeOutCubic);
          return FadeTransition(
            opacity: curved,
            child: SlideTransition(
              position: Tween<Offset>(begin: const Offset(0, 0.04), end: Offset.zero).animate(curved),
              child: child,
            ),
          );
        },
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: state,
      builder: (context, _) {
        return Scaffold(
          backgroundColor: AppTheme.background,
          body: SafeArea(
            child: Column(
              children: [
                _SubsHeader(
                  onBack: () => Navigator.of(context).maybePop(),
                  onAdd: () => SubscriptionSheet.show(context, state),
                ),
                Expanded(
                  child: _SubsBody(state: state),
                ),
              ],
            ),
          ),
        );
      },
    );
  }
}

class _SubsHeader extends StatelessWidget {
  final VoidCallback onBack;
  final VoidCallback onAdd;

  const _SubsHeader({required this.onBack, required this.onAdd});

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 8, 16, 8),
      child: Row(
        children: [
          IconButton(
            onPressed: onBack,
            icon: const Icon(Icons.arrow_back_rounded, size: 22),
            tooltip: 'Back',
          ),
          const SizedBox(width: 2),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Subscriptions',
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 24,
                    fontWeight: FontWeight.w700,
                    letterSpacing: -0.9,
                  ),
                ),
                Text(
                  'Every monthly bill in one place',
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 12.5),
                ),
              ],
            ),
          ),
          FilledButton.icon(
            onPressed: onAdd,
            icon: const Icon(Icons.add_rounded, size: 18),
            label: const Text('Add'),
            style: FilledButton.styleFrom(
              minimumSize: const Size(0, 40),
              padding: const EdgeInsets.symmetric(horizontal: 14),
            ),
          ),
        ],
      ),
    );
  }
}

class _SubsBody extends StatefulWidget {
  final FinanceState state;

  const _SubsBody({required this.state});

  @override
  State<_SubsBody> createState() => _SubsBodyState();
}

class _SubsBodyState extends State<_SubsBody> {
  int _filter = 0;

  @override
  Widget build(BuildContext context) {
    final state = widget.state;
    final now = DateTime.now();
    final bills = state.recurringExpenses;
    final total = state.monthlyRecurringTotal;
    final due = state.recurringDueThisMonth;
    final paidCount = state.recurringPaidCountThisMonth;
    final activeCount = state.activeRecurringExpenses.length;

    final filtered = bills.where((bill) {
      switch (_filter) {
        case 1:
          return bill.isActive && !bill.isPaidFor(now) && !bill.dueDateFor(now).isAfter(now);
        case 2:
          return bill.isActive && bill.isPaidFor(now);
        case 3:
          return !bill.isActive;
        default:
          return true;
      }
    }).toList()
      ..sort((a, b) {
        final aPaid = a.isPaidFor(now);
        final bPaid = b.isPaidFor(now);
        if (aPaid != bPaid) return aPaid ? 1 : -1;
        return a.dayOfMonth.compareTo(b.dayOfMonth);
      });

    return ListView(
      padding: const EdgeInsets.fromLTRB(AppTheme.pagePadding, 8, AppTheme.pagePadding, 120),
      children: [
        _MonthlyHero(
          total: total,
          activeCount: activeCount,
          paidCount: paidCount,
          dueCount: due.length,
          nextBill: state.nextRecurringDue,
          onAdd: () => SubscriptionSheet.show(context, state),
        ),
        const SizedBox(height: 16),
        BluppSegmentedTabs(
          labels: const ['All', 'Due', 'Paid', 'Paused'],
          selectedIndex: _filter,
          onChanged: (i) => setState(() => _filter = i),
        ),
        const SizedBox(height: 16),
        if (bills.isEmpty)
          BluppEmptyState(
            icon: Icons.event_repeat_rounded,
            title: 'No subscriptions yet',
            description: 'Add rent, phone, streaming or gym bills. Blupp tracks the monthly total and can log each bill when it is due.',
            actionLabel: 'Add your first bill',
            onAction: () => SubscriptionSheet.show(context, state),
          )
        else if (filtered.isEmpty)
          Padding(
            padding: const EdgeInsets.only(top: 32),
            child: Center(
              child: Text(
                'Nothing here right now.',
                style: TextStyle(color: AppTheme.textMuted, fontSize: 13),
              ),
            ),
          )
        else ...[
          BluppSectionHeader(
            title: _filter == 0 ? 'This month' : 'Filtered bills',
            subtitle: 'Tap a bill to edit it. Check the circle to log or undo payment.',
          ),
          ...filtered.asMap().entries.map((entry) {
            final bill = entry.value;
            return Padding(
              padding: const EdgeInsets.only(bottom: 10),
              child: _SubscriptionRow(
                bill: bill,
                state: state,
                onTap: () => SubscriptionSheet.show(context, state, bill: bill),
              ).animateFade(entry.key),
            );
          }),
          const SizedBox(height: 16),
          _SubsAdvice(state: state),
        ],
      ],
    );
  }
}

class _MonthlyHero extends StatelessWidget {
  final double total;
  final int activeCount;
  final int paidCount;
  final int dueCount;
  final RecurringExpense? nextBill;
  final VoidCallback onAdd;

  const _MonthlyHero({
    required this.total,
    required this.activeCount,
    required this.paidCount,
    required this.dueCount,
    required this.nextBill,
    required this.onAdd,
  });

  @override
  Widget build(BuildContext context) {
    final progress = activeCount == 0 ? 0.0 : paidCount / activeCount;
    const ink = Color(0xFF0B0B0D);
    return Container(
      padding: const EdgeInsets.all(22),
      decoration: BoxDecoration(
        color: AppTheme.accentLime,
        borderRadius: BorderRadius.circular(AppTheme.radiusLg),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Container(
                width: 40,
                height: 40,
                decoration: BoxDecoration(
                  color: ink.withValues(alpha: 0.12),
                  shape: BoxShape.circle,
                ),
                child: const Icon(Icons.event_repeat_rounded, size: 20, color: ink),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'MONTHLY SUBSCRIPTIONS',
                      style: TextStyle(
                        color: ink.withValues(alpha: 0.72),
                        fontSize: 10.5,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 0.8,
                      ),
                    ),
                    const SizedBox(height: 2),
                    BluppAmountText(
                      formatted: AppTheme.formatCurrency(total),
                      size: 30,
                      color: ink,
                      decimalColor: ink.withValues(alpha: 0.52),
                    ),
                  ],
                ),
              ),
              if (dueCount > 0)
                Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
                  decoration: BoxDecoration(
                    color: ink,
                    borderRadius: BorderRadius.circular(AppTheme.radiusPill),
                  ),
                  child: Text(
                    '$dueCount due',
                    style: const TextStyle(
                      color: AppTheme.accentLime,
                      fontSize: 11,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 16),
          ClipRRect(
            borderRadius: BorderRadius.circular(AppTheme.radiusPill),
            child: LinearProgressIndicator(
              value: progress.clamp(0.0, 1.0),
              minHeight: 6,
              backgroundColor: ink.withValues(alpha: 0.16),
              valueColor: const AlwaysStoppedAnimation(ink),
            ),
          ),
          const SizedBox(height: 10),
          Row(
            children: [
              Text(
                '$paidCount of $activeCount paid this month',
                style: TextStyle(
                  color: ink.withValues(alpha: 0.85),
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                ),
              ),
              const Spacer(),
              if (nextBill != null)
                Flexible(
                  child: Text(
                    'Next: ${nextBill!.title} · ${_dayLabel(nextBill!.dueDateFor(DateTime.now()))}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: ink.withValues(alpha: 0.68),
                      fontSize: 11.5,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
            ],
          ),
        ],
      ),
    );
  }

  static String _dayLabel(DateTime date) {
    const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    return '${date.day} ${months[date.month - 1]}';
  }
}

class _SubscriptionRow extends StatelessWidget {
  final RecurringExpense bill;
  final FinanceState state;
  final VoidCallback onTap;

  const _SubscriptionRow({
    required this.bill,
    required this.state,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final category = state.getCategoryById(bill.categoryId);
    final bank = state.getBankById(bill.bankAccountId);
    final now = DateTime.now();
    final paid = bill.isPaidFor(now);
    final dueDate = bill.dueDateFor(now);
    final overdue = !paid && bill.isActive && dueDate.isBefore(DateTime(now.year, now.month, now.day));

    return BluppCard(
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 13),
      onTap: onTap,
      borderColor: overdue ? AppTheme.expenseCoral.withValues(alpha: 0.45) : null,
      child: Row(
        children: [
          BluppIconTile(
            icon: category.icon,
            color: category.color,
            size: 42,
            iconSize: 20,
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
                        bill.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          color: AppTheme.textPrimary,
                          fontSize: 14,
                          fontWeight: FontWeight.w600,
                          letterSpacing: -0.2,
                        ),
                      ),
                    ),
                    if (!bill.isActive) ...[
                      const SizedBox(width: 6),
                      BluppPill(label: 'Paused', color: AppTheme.textMuted),
                    ] else if (paid) ...[
                      const SizedBox(width: 6),
                      const BluppPill(label: 'Paid', icon: Icons.check_rounded),
                    ] else if (overdue) ...[
                      const SizedBox(width: 6),
                      BluppPill(label: 'Overdue', color: AppTheme.expenseCoral),
                    ],
                  ],
                ),
                const SizedBox(height: 3),
                Text(
                  'Every ${bill.dayOfMonth}${_ordinal(bill.dayOfMonth)}${bank != null ? ' · ${bank.name}' : ''}${bill.autoPost ? ' · Auto' : ''}',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 11.5),
                ),
              ],
            ),
          ),
          const SizedBox(width: 8),
          Column(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Text(
                AppTheme.formatCurrency(bill.amount),
                style: AppTheme.numeric(size: 14, weight: FontWeight.w700, letterSpacing: -0.3),
              ),
              const SizedBox(height: 6),
              Semantics(
                button: true,
                label: paid ? 'Mark ${bill.title} unpaid' : 'Log ${bill.title} as paid',
                child: GestureDetector(
                  onTap: () {
                    if (paid) {
                      state.markRecurringUnpaid(bill.id);
                    } else {
                      state.markRecurringPaid(bill.id);
                    }
                  },
                  child: AnimatedContainer(
                    duration: AppTheme.motionFast,
                    width: 28,
                    height: 28,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      color: paid ? AppTheme.primaryTeal : Colors.transparent,
                      border: Border.all(
                        color: paid ? AppTheme.primaryTeal : AppTheme.surfaceBorder,
                        width: 1.5,
                      ),
                    ),
                    child: Icon(
                      paid ? Icons.check_rounded : Icons.add_rounded,
                      size: 16,
                      color: paid ? AppTheme.textOnAccent : AppTheme.textMuted,
                    ),
                  ),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  static String _ordinal(int day) {
    if (day >= 11 && day <= 13) return 'th';
    switch (day % 10) {
      case 1:
        return 'st';
      case 2:
        return 'nd';
      case 3:
        return 'rd';
      default:
        return 'th';
    }
  }
}

class _SubsAdvice extends StatelessWidget {
  final FinanceState state;

  const _SubsAdvice({required this.state});

  @override
  Widget build(BuildContext context) {
    final income = state.totalIncomeThisMonth;
    final total = state.monthlyRecurringTotal;
    if (income <= 0 || total <= 0) return const SizedBox.shrink();
    final share = (total / income * 100).clamp(0.0, 999.0);
    final healthy = share <= 15;
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: AppTheme.cardDecoration(),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          BluppIconTile(
            icon: healthy ? Icons.verified_rounded : Icons.warning_amber_rounded,
            color: healthy ? AppTheme.primaryTeal : AppTheme.warningAmber,
            size: 36,
            iconSize: 18,
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  healthy ? 'Subscriptions look healthy' : 'Subscriptions are heavy',
                  style: TextStyle(
                    color: AppTheme.textPrimary,
                    fontSize: 13.5,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                const SizedBox(height: 4),
                Text(
                  'They take ${share.toStringAsFixed(1)}% of this month\'s income. '
                  '${healthy ? 'Under 15% keeps room for savings.' : 'Aim under 15% and pause what you do not use.'}',
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 12, height: 1.45),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Create / edit a monthly bill.
class SubscriptionSheet extends StatefulWidget {
  final FinanceState state;
  final RecurringExpense? bill;

  const SubscriptionSheet({super.key, required this.state, this.bill});

  static Future<void> show(BuildContext context, FinanceState state, {RecurringExpense? bill}) {
    return showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (_) => SubscriptionSheet(state: state, bill: bill),
    );
  }

  @override
  State<SubscriptionSheet> createState() => _SubscriptionSheetState();
}

class _SubscriptionSheetState extends State<SubscriptionSheet> {
  late final TextEditingController _titleController;
  late final TextEditingController _amountController;
  late final TextEditingController _noteController;
  late String _categoryId;
  late String _bankId;
  late int _dayOfMonth;
  late bool _autoPost;
  late bool _isActive;
  String? _error;

  bool get _isEditing => widget.bill != null;

  @override
  void initState() {
    super.initState();
    final bill = widget.bill;
    _titleController = TextEditingController(text: bill?.title ?? '');
    _amountController = TextEditingController(
      text: bill == null ? '' : bill.amount.toStringAsFixed(2),
    );
    _noteController = TextEditingController(text: bill?.note ?? '');
    _categoryId = bill?.categoryId ?? 'entertainment';
    _bankId = bill?.bankAccountId ??
        (widget.state.bankAccounts.isNotEmpty ? widget.state.bankAccounts.first.id : '');
    _dayOfMonth = bill?.dayOfMonth ?? DateTime.now().day.clamp(1, 28);
    _autoPost = bill?.autoPost ?? true;
    _isActive = bill?.isActive ?? true;
  }

  @override
  void dispose() {
    _titleController.dispose();
    _amountController.dispose();
    _noteController.dispose();
    super.dispose();
  }

  void _save() {
    final title = _titleController.text.trim();
    final amount = double.tryParse(_amountController.text.replaceAll(',', '.').trim());
    if (title.isEmpty) {
      setState(() => _error = 'Give the bill a name.');
      return;
    }
    if (amount == null || amount <= 0) {
      setState(() => _error = 'Enter an amount greater than zero.');
      return;
    }
    final existing = widget.bill;
    if (existing == null) {
      final bill = RecurringExpense(
        id: 'sub_${DateTime.now().millisecondsSinceEpoch}',
        title: title,
        amount: amount,
        categoryId: _categoryId,
        bankAccountId: _bankId,
        dayOfMonth: _dayOfMonth,
        startDate: DateTime.now(),
        autoPost: _autoPost,
        note: _noteController.text.trim().isEmpty ? null : _noteController.text.trim(),
      );
      widget.state.addRecurringExpense(bill);
      widget.state.runSubscriptionAutomation();
    } else {
      widget.state.updateRecurringExpense(existing.copyWith(
        title: title,
        amount: amount,
        categoryId: _categoryId,
        bankAccountId: _bankId,
        dayOfMonth: _dayOfMonth,
        autoPost: _autoPost,
        isActive: _isActive,
        note: _noteController.text.trim().isEmpty ? null : _noteController.text.trim(),
      ));
    }
    Navigator.of(context).pop();
  }

  Future<void> _delete() async {
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Delete subscription?'),
        content: Text(
          'This stops tracking "${widget.bill!.title}". Expenses already logged stay in your history.',
        ),
        actions: [
          TextButton(onPressed: () => Navigator.of(ctx).pop(false), child: const Text('Cancel')),
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(true),
            child: const Text('Delete', style: TextStyle(color: AppTheme.expenseCoral)),
          ),
        ],
      ),
    );
    if (confirmed == true && mounted) {
      widget.state.deleteRecurringExpense(widget.bill!.id);
      Navigator.of(context).pop();
    }
  }

  @override
  Widget build(BuildContext context) {
    final bottomInset = MediaQuery.viewInsetsOf(context).bottom;
    final categories = widget.state.categories
        .where((c) => c.type == TransactionType.expense)
        .where((c) => !const ['bank_transfer', 'investment_deposit'].contains(c.id))
        .toList();

    return Padding(
      padding: EdgeInsets.only(bottom: bottomInset),
      child: ConstrainedBox(
        constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.92),
        child: Material(
          color: AppTheme.surface,
          clipBehavior: Clip.antiAlias,
          shape: RoundedRectangleBorder(
            borderRadius: const BorderRadius.vertical(top: Radius.circular(AppTheme.radiusXl)),
            side: BorderSide(color: AppTheme.surfaceBorder),
          ),
          child: SingleChildScrollView(
          padding: const EdgeInsets.fromLTRB(20, 0, 20, 24),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              BluppSheetHeader(
                title: _isEditing ? 'Edit subscription' : 'New subscription',
                subtitle: 'A bill that repeats every month',
                trailing: IconButton(
                  onPressed: () => Navigator.of(context).pop(),
                  icon: const Icon(Icons.close_rounded, size: 20),
                ),
              ),
              _FieldLabel('Bill name'),
              TextField(
                controller: _titleController,
                textCapitalization: TextCapitalization.words,
                decoration: const InputDecoration(hintText: 'e.g. Netflix, rent, phone plan'),
              ),
              const SizedBox(height: 14),
              _FieldLabel('Amount per month'),
              TextField(
                controller: _amountController,
                keyboardType: const TextInputType.numberWithOptions(decimal: true),
                decoration: const InputDecoration(prefixText: 'RM ', hintText: '0.00'),
              ),
              const SizedBox(height: 14),
              _FieldLabel('Category'),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: categories.map((cat) {
                  final selected = _categoryId == cat.id;
                  return ChoiceChip(
                    selected: selected,
                    onSelected: (_) => setState(() => _categoryId = cat.id),
                    avatar: Icon(cat.icon, size: 15, color: selected ? cat.color : AppTheme.textMuted),
                    label: Text(cat.name.split(' & ').first),
                    labelStyle: TextStyle(
                      color: selected ? AppTheme.textPrimary : AppTheme.textSecondary,
                      fontSize: 12,
                      fontWeight: selected ? FontWeight.w600 : FontWeight.w500,
                    ),
                  );
                }).toList(),
              ),
              const SizedBox(height: 14),
              _FieldLabel('Pay from'),
              if (widget.state.bankAccounts.isEmpty)
                Container(
                  padding: const EdgeInsets.all(12),
                  decoration: BoxDecoration(
                    color: AppTheme.surfaceLight,
                    borderRadius: BorderRadius.circular(AppTheme.radiusSm),
                  ),
                  child: Text(
                    'No bank account yet. The bill will still be tracked; add a bank later to log payments against it.',
                    style: TextStyle(color: AppTheme.textMuted, fontSize: 12, height: 1.4),
                  ),
                )
              else
                DropdownButtonFormField<String>(
                  initialValue: _bankId,
                  isExpanded: true,
                  decoration: const InputDecoration(),
                  items: widget.state.bankAccounts
                      .map((bank) => DropdownMenuItem(
                            value: bank.id,
                            child: Text(
                              '${bank.name} · ${bank.accountNumber}',
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                            ),
                          ))
                      .toList(),
                  onChanged: (v) => setState(() => _bankId = v ?? _bankId),
                ),
              const SizedBox(height: 14),
              _FieldLabel('Due day of month'),
              DropdownButtonFormField<int>(
                initialValue: _dayOfMonth,
                decoration: const InputDecoration(),
                items: List.generate(31, (i) => i + 1)
                    .map((day) => DropdownMenuItem(
                          value: day,
                          child: Text('Day $day'),
                        ))
                    .toList(),
                onChanged: (v) => setState(() => _dayOfMonth = v ?? _dayOfMonth),
              ),
              const SizedBox(height: 10),
              SwitchListTile.adaptive(
                contentPadding: EdgeInsets.zero,
                activeThumbColor: AppTheme.textOnAccent,
                activeTrackColor: AppTheme.accentLime,
                title: const Text('Auto-log when due', style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w600)),
                subtitle: Text(
                  'Adds the expense automatically on the due date.',
                  style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                ),
                value: _autoPost,
                onChanged: (v) => setState(() => _autoPost = v),
              ),
              if (_isEditing)
                SwitchListTile.adaptive(
                  contentPadding: EdgeInsets.zero,
                  activeThumbColor: AppTheme.textOnAccent,
                  activeTrackColor: AppTheme.accentLime,
                  title: const Text('Active subscription', style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w600)),
                  subtitle: Text(
                    'Turn off to pause without deleting.',
                    style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
                  ),
                  value: _isActive,
                  onChanged: (v) => setState(() => _isActive = v),
                ),
              const SizedBox(height: 6),
              _FieldLabel('Note (optional)'),
              TextField(
                controller: _noteController,
                maxLines: 2,
                decoration: const InputDecoration(hintText: 'Plan details, cancellation info…'),
              ),
              if (_error != null) ...[
                const SizedBox(height: 12),
                Text(_error!, style: const TextStyle(color: AppTheme.expenseCoral, fontSize: 12.5)),
              ],
              const SizedBox(height: 20),
              SizedBox(
                width: double.infinity,
                child: FilledButton(
                  onPressed: _save,
                  child: Text(_isEditing ? 'Save changes' : 'Add subscription'),
                ),
              ),
              if (_isEditing) ...[
                const SizedBox(height: 8),
                SizedBox(
                  width: double.infinity,
                  child: TextButton(
                    onPressed: _delete,
                    style: TextButton.styleFrom(foregroundColor: AppTheme.expenseCoral),
                    child: const Text('Delete subscription'),
                  ),
                ),
              ],
            ],
          ),
        ),
        ),
      ),
    );
  }
}

class _FieldLabel extends StatelessWidget {
  final String text;
  const _FieldLabel(this.text);

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.only(bottom: 7),
      child: Text(
        text,
        style: TextStyle(
          color: AppTheme.textSecondary,
          fontSize: 12,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}

extension on Widget {
  Widget animateFade(int index) {
    return TweenAnimationBuilder<double>(
      tween: Tween(begin: 0, end: 1),
      duration: const Duration(milliseconds: 240),
      curve: Curves.easeOutCubic,
      builder: (context, value, child) => Opacity(
        opacity: value,
        child: Transform.translate(offset: Offset(0, 8 * (1 - value)), child: child),
      ),
      child: this,
    );
  }
}
