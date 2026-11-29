import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:blupp/models/finance_state.dart';
import 'package:blupp/screens/subscriptions_screen.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({'blupp_cookie_consent_accepted': true});
  });

  test('RecurringExpense clamps due day on short months and tracks payment cycle', () {
    final state = FinanceState(initialAuthenticated: true);
    final bank = state.bankAccounts.first;
    final initialBankBalance = bank.balance;
    final initialExpenses = state.totalExpensesThisMonth;

    final bill = RecurringExpense(
      id: 'sub_test_1',
      title: 'Gym Membership',
      amount: 120.0,
      categoryId: 'health',
      bankAccountId: bank.id,
      dayOfMonth: 31,
      startDate: DateTime(2026, 1, 1),
      autoPost: false,
    );

    // Day 31 clamps to Feb 28 in non-leap year 2026
    expect(bill.dueDateFor(DateTime(2026, 2, 1)), equals(DateTime(2026, 2, 28)));

    state.addRecurringExpense(bill);
    expect(state.getRecurringById('sub_test_1'), isNotNull);

    // Pay bill -> logs expense & deducts bank balance
    state.markRecurringPaid('sub_test_1');
    final paidBill = state.getRecurringById('sub_test_1')!;
    expect(paidBill.isPaidFor(DateTime.now()), isTrue);
    expect(bank.balance, closeTo(initialBankBalance - 120.0, 0.01));
    expect(state.totalExpensesThisMonth, closeTo(initialExpenses + 120.0, 0.01));

    // Mark unpaid -> removes generated expense & restores bank balance
    state.markRecurringUnpaid('sub_test_1');
    final unpaidBill = state.getRecurringById('sub_test_1')!;
    expect(unpaidBill.isPaidFor(DateTime.now()), isFalse);
    expect(bank.balance, closeTo(initialBankBalance, 0.01));
    expect(state.totalExpensesThisMonth, closeTo(initialExpenses, 0.01));

    // Pause excludes bill from monthlyRecurringTotal
    final totalBeforePause = state.monthlyRecurringTotal;
    state.setRecurringExpenseActive('sub_test_1', false);
    expect(state.monthlyRecurringTotal, closeTo(totalBeforePause - 120.0, 0.01));
  });

  testWidgets('SubscriptionsScreen renders hero, filters, and opens add sheet', (tester) async {
    final state = FinanceState(initialAuthenticated: true);
    await tester.pumpWidget(MaterialApp(home: SubscriptionsScreen(state: state)));
    await tester.pumpAndSettle();

    expect(find.text('Subscriptions'), findsOneWidget);
    expect(find.text('MONTHLY SUBSCRIPTIONS'), findsOneWidget);
    expect(find.text('All'), findsOneWidget);
    expect(find.text('Due'), findsOneWidget);
    expect(find.text('Paid'), findsOneWidget);
    expect(find.text('Paused'), findsOneWidget);

    await tester.tap(find.text('Add'));
    await tester.pumpAndSettle();
    expect(find.text('New subscription'), findsOneWidget);
  });
}
