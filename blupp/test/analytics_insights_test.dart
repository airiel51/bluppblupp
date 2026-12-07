import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:blupp/models/finance_state.dart';
import 'package:blupp/screens/analytics_screen.dart';

void main() {
  setUp(() {
    SharedPreferences.setMockInitialValues({'blupp_cookie_consent_accepted': true});
  });

  testWidgets('AnalyticsScreen Insights tab renders dynamic insights and timeless notes', (tester) async {
    final state = FinanceState(initialAuthenticated: true);
    await tester.pumpWidget(MaterialApp(home: AnalyticsScreen(state: state)));
    await tester.pumpAndSettle();

    expect(find.text('Insights'), findsOneWidget);

    await tester.tap(find.text('Insights'));
    await tester.pumpAndSettle();

    expect(find.text('MONTHLY PULSE'), findsOneWidget);
    expect(find.text('Worth Noting'), findsOneWidget);
    expect(find.text('Good to Keep in Mind'), findsOneWidget);
    expect(find.text('Try the 24-hour pause on non-essentials'), findsOneWidget);
  });

  testWidgets('AnalyticsScreen Insights tab handles empty state cleanly', (tester) async {
    final state = FinanceState(initialAuthenticated: false);
    await tester.pumpWidget(MaterialApp(home: AnalyticsScreen(state: state)));
    await tester.pumpAndSettle();

    await tester.tap(find.text('Insights'));
    await tester.pumpAndSettle();

    expect(find.text('A clean slate for the month'), findsOneWidget);
    expect(find.text('Your personal takeaways will appear here'), findsOneWidget);
    expect(find.text('Good to Keep in Mind'), findsOneWidget);
  });
}
