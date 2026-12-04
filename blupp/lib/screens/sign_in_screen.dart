import 'dart:async';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../services/universal_face_id/universal_face_id.dart';
import 'package:supabase_flutter/supabase_flutter.dart';
import '../models/finance_state.dart';
import '../services/supabase_service.dart';
import '../widgets/blupp_states.dart';
import '../widgets/blupp_forms.dart';
import '../widgets/blupp_logo.dart';
import '../theme/app_theme.dart';

/// Organic top curved black swoop clipper matching dailyflutterui reference
class OrganicTopSwoopClipper extends CustomClipper<Path> {
  @override
  Path getClip(Size size) {
    final w = size.width;
    final h = size.height;
    final path = Path();
    path.lineTo(0, h * 0.90);

    // Dynamic organic wave: dips gently on the left, then swoops gracefully upward towards the top right
    final p1 = Offset(w * 0.35, h * 1.05);
    final p2 = Offset(w * 0.65, h * 0.88);
    path.quadraticBezierTo(p1.dx, p1.dy, p2.dx, p2.dy);

    final p3 = Offset(w * 0.88, h * 0.72);
    final p4 = Offset(w, h * 0.74);
    path.quadraticBezierTo(p3.dx, p3.dy, p4.dx, p4.dy);

    path.lineTo(w, 0);
    path.close();
    return path;
  }

  @override
  bool shouldReclip(covariant CustomClipper<Path> oldClipper) => false;
}

enum AuthView { welcome, signIn, signUp }

class SignInScreen extends StatefulWidget {
  final FinanceState state;

  const SignInScreen({super.key, required this.state});

  @override
  State<SignInScreen> createState() => _SignInScreenState();
}

class _SignInScreenState extends State<SignInScreen> {
  final _signInFormKey = GlobalKey<FormState>();
  final _signUpFormKey = GlobalKey<FormState>();
  final _emailController = TextEditingController();
  final _passwordController = TextEditingController();
  final _nameController = TextEditingController();
  final _confirmPasswordController = TextEditingController();

  AuthView _currentView = AuthView.signIn;
  bool _obscurePassword = true;
  String? _formErrorWhere;
  String? _formErrorWhy;
  StreamSubscription<AuthState>? _authSubscription;

  @override
  void initState() {
    super.initState();
    _passwordController.addListener(() {
      if (mounted) setState(() {});
    });
    _authSubscription = SupabaseService.instance.authStateChanges?.listen((data) {
      if (data.event == AuthChangeEvent.passwordRecovery) {
        if (mounted) {
          _showForgotPasswordDialog(startAtStep3: true);
        }
      }
    });
  }

  @override
  void dispose() {
    _authSubscription?.cancel();
    _emailController.dispose();
    _passwordController.dispose();
    _nameController.dispose();
    _confirmPasswordController.dispose();
    super.dispose();
  }

  void _handleSubmit() async {
    widget.state.clearAuthError();
    setState(() {
      _formErrorWhere = null;
      _formErrorWhy = null;
    });

    final isSignUp = _currentView == AuthView.signUp;

    if (isSignUp && _nameController.text.trim().isEmpty) {
      setState(() {
        _formErrorWhere = "Full Name";
        _formErrorWhy = "Name cannot be empty. Please enter your full name.";
      });
      return;
    }

    final email = _emailController.text.trim();
    if (email.isEmpty) {
      setState(() {
        _formErrorWhere = "Email Address";
        _formErrorWhy = "Email address cannot be left empty.";
      });
      return;
    }
    if (!email.contains('@') || !email.contains('.')) {
      setState(() {
        _formErrorWhere = "Email Address";
        _formErrorWhy = "Invalid format. Must include '@' and domain (e.g. name@domain.com).";
      });
      return;
    }

    final password = _passwordController.text;
    if (password.isEmpty) {
      setState(() {
        _formErrorWhere = "Password";
        _formErrorWhy = "Please enter your password to continue.";
      });
      return;
    }
    if (password.length < 6) {
      setState(() {
        _formErrorWhere = "Password";
        _formErrorWhy = "Password is too short. Minimum 6 characters required.";
      });
      return;
    }

    FocusScope.of(context).unfocus();

    if (isSignUp && _passwordController.text != _confirmPasswordController.text) {
      setState(() {
        _formErrorWhere = "Confirm password";
        _formErrorWhy = "Passwords don't match. Type the same one twice.";
      });
      return;
    }

    if (isSignUp) {
      final success = await widget.state.signUp(
        email: email,
        password: password,
        name: _nameController.text.trim().isNotEmpty ? _nameController.text.trim() : null,
      );
      if (!mounted) return;
      if (widget.state.requiresSignUpVerification) {
        _showSignUpVerificationDialog(
          email: email,
          name: _nameController.text.trim().isNotEmpty ? _nameController.text.trim() : null,
        );
      } else if (!success && widget.state.authError != null) {
        _showErrorSnackBar(widget.state.authError!);
      }
    } else {
      final success = await widget.state.signIn(
        email: email,
        password: password,
      );
      if (!mounted) return;
      if (success) {
        SharedPreferences.getInstance().then((prefs) {
          prefs.setString('blupp_saved_email', email);
          prefs.setString('blupp_saved_password', password);
        }).catchError((_) {});
      } else if (widget.state.authError != null) {
        _showErrorSnackBar(widget.state.authError!);
      }
    }
  }

  Future<void> _handleFaceIdSignIn() async {
    if (widget.state.isAuthLoading) return;
    final prefs = await SharedPreferences.getInstance();
    final savedEmail = prefs.getString('blupp_saved_email') ?? '';
    final savedPassword = prefs.getString('blupp_saved_password') ?? '';

    if (savedEmail.isEmpty || savedPassword.isEmpty) {
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('Log in with email & password once to link Face ID'),
          backgroundColor: AppTheme.surfaceElevated,
          behavior: SnackBarBehavior.floating,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        ),
      );
      return;
    }

    final ok = await UniversalFaceId.authenticate();
    if (!mounted) return;
    if (ok) {
      await widget.state.signIn(email: savedEmail, password: savedPassword);
    } else {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: const Text('Face ID authentication failed'),
          backgroundColor: AppTheme.surfaceElevated,
          behavior: SnackBarBehavior.floating,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        ),
      );
    }
  }

  void _showErrorSnackBar(String error) {
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        backgroundColor: const Color(0xFFE11D48),
        behavior: SnackBarBehavior.floating,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
        content: Row(
          children: [
            const Icon(Icons.error_outline_rounded, color: Colors.white, size: 20),
            const SizedBox(width: 10),
            Expanded(
              child: Text(
                error,
                style: const TextStyle(color: Colors.white, fontWeight: FontWeight.w600, fontSize: 13),
              ),
            ),
          ],
        ),
      ),
    );
  }

  void _showSignUpVerificationDialog({required String email, String? name}) {
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (ctx) {
        return _SignUpVerificationSheet(
          email: email,
          name: name,
          state: widget.state,
        );
      },
    );
  }

  void _showForgotPasswordDialog({bool startAtStep3 = false}) {
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (ctx) {
        return _ForgotPasswordSheet(
          initialEmail: _emailController.text,
          state: widget.state,
          initialStep: startAtStep3 ? 3 : 1,
          onSuccess: (email) {
            _emailController.text = email;
            _passwordController.clear();
          },
        );
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final screenWidth = MediaQuery.of(context).size.width;
    final isDesktop = screenWidth >= 600;
    final isFull = widget.state.isFullScreenLayout || !isDesktop;
    final isSignUp = _currentView == AuthView.signUp;
    final topPadding = MediaQuery.paddingOf(context).top;
    final bottomPadding = MediaQuery.paddingOf(context).bottom;

    if (isFull) {
      // 1. FULL SCREEN LAYOUT (Default for Web & Mobile)
      // The organic wave flows edge-to-edge across the entire browser viewport width
      return Scaffold(
        backgroundColor: AppTheme.background,
        body: Container(
          width: double.infinity,
          height: double.infinity,
          decoration: BoxDecoration(
            color: AppTheme.background,
            gradient: RadialGradient(
              center: const Alignment(0.6, -0.7),
              radius: 1.3,
              colors: [
                AppTheme.accentLime.withValues(alpha: 0.16),
                AppTheme.accentLavender.withValues(alpha: 0.06),
                Colors.transparent,
              ],
            ),
          ),
          child: SingleChildScrollView(
            physics: const BouncingScrollPhysics(
              parent: AlwaysScrollableScrollPhysics(),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // Top Organic Wave Header spans FULL 100% SCREEN WIDTH
                _buildTopSwoopBanner(
                  topPadding: isDesktop ? 20 : topPadding,
                  isSignUp: isSignUp,
                ),

                // Form Content gracefully proportioned to fit both web screen & phone screen
                Center(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 480),
                    child: Padding(
                      padding: EdgeInsets.fromLTRB(
                        28,
                        16,
                        28,
                        isDesktop ? 48 : (bottomPadding + 24),
                      ),
                      child: AnimatedSize(
                        duration: MediaQuery.disableAnimationsOf(context)
                            ? Duration.zero
                            : const Duration(milliseconds: 260),
                        curve: AppTheme.easeOut,
                        alignment: Alignment.topCenter,
                        child: AnimatedSwitcher(
                          duration: MediaQuery.disableAnimationsOf(context)
                              ? Duration.zero
                              : const Duration(milliseconds: 300),
                          switchInCurve: const Cubic(0.16, 1.0, 0.3, 1.0),
                          switchOutCurve: Curves.easeInCubic,
                          transitionBuilder: (child, anim) {
                            final isIncoming = child.key == ValueKey(_currentView);
                            final dir = _currentView == AuthView.signUp ? 1.0 : -1.0;
                            final dx = (isIncoming ? 0.08 : -0.05) * dir;
                            return FadeTransition(
                              opacity: anim,
                              child: SlideTransition(
                                position: Tween<Offset>(
                                  begin: Offset(dx, 0),
                                  end: Offset.zero,
                                ).animate(anim),
                                child: ScaleTransition(
                                  scale: Tween<double>(begin: 0.97, end: 1.0).animate(anim),
                                  child: child,
                                ),
                              ),
                            );
                          },
                          child: KeyedSubtree(
                            key: ValueKey(_currentView),
                            child: _buildFormBody(isSignUp),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      );
    } else {
      // 2. FOCUSED CARD VIEW (Customizable option for desktop web)
      return Scaffold(
        backgroundColor: AppTheme.background,
        body: Container(
          width: double.infinity,
          height: double.infinity,
          decoration: BoxDecoration(
            color: AppTheme.background,
            gradient: RadialGradient(
              center: const Alignment(0.5, -0.6),
              radius: 1.2,
              colors: [
                AppTheme.accentLime.withValues(alpha: 0.16),
                AppTheme.accentLavender.withValues(alpha: 0.06),
                Colors.transparent,
              ],
            ),
          ),
          child: Center(
            child: SingleChildScrollView(
              physics: const BouncingScrollPhysics(
                parent: AlwaysScrollableScrollPhysics(),
              ),
              padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 36),
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 460),
                child: Container(
                  decoration: BoxDecoration(
                    color: AppTheme.surface,
                    borderRadius: BorderRadius.circular(28),
                    border: Border.all(
                      color: AppTheme.surfaceBorder,
                      width: 1.0,
                    ),
                    boxShadow: [
                      BoxShadow(
                        color: Colors.black.withValues(alpha: AppTheme.isDark ? 0.55 : 0.12),
                        blurRadius: 40,
                        offset: const Offset(0, 18),
                      ),
                      if (AppTheme.isDark)
                        BoxShadow(
                          color: AppTheme.primaryTeal.withValues(alpha: AppTheme.isDark ? 0.04 : 0.01),
                          blurRadius: 32,
                          spreadRadius: -4,
                        ),
                    ],
                  ),
                  clipBehavior: Clip.antiAlias,
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      _buildTopSwoopBanner(
                        topPadding: 16,
                        isSignUp: isSignUp,
                      ),
                      Padding(
                        padding: const EdgeInsets.fromLTRB(32, 14, 32, 28),
                        child: AnimatedSize(
                        duration: MediaQuery.disableAnimationsOf(context)
                            ? Duration.zero
                            : const Duration(milliseconds: 260),
                        curve: AppTheme.easeOut,
                        alignment: Alignment.topCenter,
                        child: AnimatedSwitcher(
                          duration: MediaQuery.disableAnimationsOf(context)
                              ? Duration.zero
                              : const Duration(milliseconds: 300),
                          switchInCurve: const Cubic(0.16, 1.0, 0.3, 1.0),
                          switchOutCurve: Curves.easeInCubic,
                          transitionBuilder: (child, anim) {
                            final isIncoming = child.key == ValueKey(_currentView);
                            final dir = _currentView == AuthView.signUp ? 1.0 : -1.0;
                            final dx = (isIncoming ? 0.08 : -0.05) * dir;
                            return FadeTransition(
                              opacity: anim,
                              child: SlideTransition(
                                position: Tween<Offset>(
                                  begin: Offset(dx, 0),
                                  end: Offset.zero,
                                ).animate(anim),
                                child: ScaleTransition(
                                  scale: Tween<double>(begin: 0.97, end: 1.0).animate(anim),
                                  child: child,
                                ),
                              ),
                            );
                          },
                          child: KeyedSubtree(
                            key: ValueKey(_currentView),
                            child: _buildFormBody(isSignUp),
                          ),
                        ),
                      ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      );
    }
  }

  /// Editorial Hero Header with app logo, 1-sentence hook, and animated Sign In / Sign Up pill
  Widget _buildTopSwoopBanner({required double topPadding, required bool isSignUp}) {
    final reduce = MediaQuery.disableAnimationsOf(context);
    return Padding(
      padding: EdgeInsets.only(
        top: topPadding + 28,
        bottom: 12,
        left: 28,
        right: 28,
      ),
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 440),
          child: Column(
            children: [
              // Top bar: 3-dot emblem left, Need help? right
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Container(
                    width: 44,
                    height: 44,
                    decoration: BoxDecoration(
                      color: AppTheme.surface,
                      shape: BoxShape.circle,
                      border: Border.all(color: AppTheme.surfaceBorder),
                    ),
                    child: const Icon(
                      Icons.workspaces_rounded,
                      color: AppTheme.cream,
                      size: 20,
                    ),
                  ),
                  GestureDetector(
                    onTap: () => widget.state.signInDemo(),
                    child: Container(
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                      decoration: BoxDecoration(
                        color: AppTheme.surface,
                        borderRadius: BorderRadius.circular(999),
                        border: Border.all(color: AppTheme.surfaceBorder),
                      ),
                      child: Text(
                        'Need help?',
                        style: TextStyle(
                          color: AppTheme.textSecondary,
                          fontSize: 13,
                          fontWeight: FontWeight.w500,
                        ),
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: 22),
              Align(
                alignment: Alignment.centerLeft,
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text.rich(
                      TextSpan(
                        children: [
                          TextSpan(
                            text: isSignUp ? 'Start ' : 'Welcome ',
                            style: TextStyle(
                              color: AppTheme.cream,
                              fontSize: 36,
                              fontWeight: FontWeight.w700,
                              letterSpacing: -1.0,
                            ),
                          ),
                          TextSpan(
                            text: isSignUp ? 'tracking' : 'back',
                            style: TextStyle(
                              color: AppTheme.textMuted,
                              fontSize: 36,
                              fontWeight: FontWeight.w700,
                              letterSpacing: -1.0,
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 8),
                    Text(
                      isSignUp
                          ? 'Set up your wallets, budget and investments in minutes.'
                          : "Log in to see your net worth and this month's spending.",
                      style: TextStyle(
                        color: AppTheme.textSecondary,
                        fontSize: 13.5,
                        fontWeight: FontWeight.w500,
                        height: 1.4,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 24),
              // Animated sliding segmented pill (Sign In | Sign Up)
              Container(
                height: 48,
                padding: const EdgeInsets.all(4),
                decoration: BoxDecoration(
                  color: AppTheme.surface,
                  borderRadius: BorderRadius.circular(999),
                  border: Border.all(color: AppTheme.surfaceBorder),
                ),
                child: Stack(
                  children: [
                    AnimatedAlign(
                      duration: reduce ? Duration.zero : const Duration(milliseconds: 260),
                      curve: const Cubic(0.22, 1.0, 0.36, 1.0),
                      alignment: isSignUp ? Alignment.centerRight : Alignment.centerLeft,
                      child: FractionallySizedBox(
                        widthFactor: 0.5,
                        heightFactor: 1.0,
                        child: Container(
                          decoration: BoxDecoration(
                            color: AppTheme.cream,
                            borderRadius: BorderRadius.circular(999),
                            border: Border.all(color: AppTheme.accentLime, width: 1.4),
                          ),
                        ),
                      ),
                    ),
                    Row(
                      children: [
                        Expanded(
                          child: GestureDetector(
                            behavior: HitTestBehavior.opaque,
                            onTap: () {
                              if (isSignUp && _passwordController.text != _confirmPasswordController.text) {
      setState(() {
        _formErrorWhere = "Confirm password";
        _formErrorWhy = "Passwords don't match. Type the same one twice.";
      });
      return;
    }

    if (isSignUp) {
                                widget.state.clearAuthError();
                                setState(() {
                                  _currentView = AuthView.signIn;
                                  _formErrorWhere = null;
                                  _formErrorWhy = null;
                                });
                              }
                            },
                            child: Center(
                              child: Text(
                                'Sign In',
                                style: TextStyle(
                                  color: !isSignUp ? AppTheme.ink : AppTheme.textSecondary,
                                  fontSize: 13.5,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                            ),
                          ),
                        ),
                        Expanded(
                          child: GestureDetector(
                            behavior: HitTestBehavior.opaque,
                            onTap: () {
                              if (!isSignUp) {
                                widget.state.clearAuthError();
                                setState(() {
                                  _currentView = AuthView.signUp;
                                  _formErrorWhere = null;
                                  _formErrorWhy = null;
                                });
                              }
                            },
                            child: Center(
                              child: Text(
                                'Sign Up',
                                style: TextStyle(
                                  color: isSignUp ? AppTheme.ink : AppTheme.textSecondary,
                                  fontSize: 13.5,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                            ),
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildLayoutModeToggle() {
    final isFull = widget.state.isFullScreenLayout;
    return Material(
      color: Colors.transparent,
      child: Tooltip(
        message: isFull ? "Switch to Focused Card View" : "Switch to Full Screen View",
        child: InkWell(
          onTap: () => setState(() => widget.state.toggleFullScreenLayout()),
          borderRadius: BorderRadius.circular(20),
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
            decoration: BoxDecoration(
              color: Colors.white.withValues(alpha: 0.08),
              borderRadius: BorderRadius.circular(20),
              border: Border.all(
                color: Colors.white.withValues(alpha: 0.16),
                width: 1,
              ),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(
                  isFull ? Icons.fullscreen_rounded : Icons.crop_free_rounded,
                  size: 15,
                  color: AppTheme.primaryTeal,
                ),
                const SizedBox(width: 6),
                Text(
                  isFull ? "Full Screen" : "Card View",
                  style: const TextStyle(
                    color: Colors.white,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w600,
                    letterSpacing: 0.2,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  /// Authentication Form Body (Shared across Desktop & Mobile views)
  Widget _buildFormBody(bool isSignUp) {
    return Form(
      key: isSignUp ? _signUpFormKey : _signInFormKey,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // Error Banners
          if (widget.state.authError != null) ...[
            BluppErrorCard(
              where: "Authentication",
              why: widget.state.authError!,
              onRetry: () => _handleSubmit(),
              onDismiss: () => widget.state.clearAuthError(),
            ),
            const SizedBox(height: 16),
          ],
          if (_formErrorWhere != null && _formErrorWhy != null) ...[
            BluppFieldError(
              where: _formErrorWhere!,
              why: _formErrorWhy!,
            ),
            const SizedBox(height: 16),
          ],

          // Full Name (Only for Sign Up)
          if (isSignUp) ...[
            _buildSoftInputField(
              label: "Full Name",
              hint: "Enter your full name",
              controller: _nameController,
              keyboardType: TextInputType.name,
              textInputAction: TextInputAction.next,
            ),
            const SizedBox(height: 16),
          ],

          // Email Field
          _buildSoftInputField(
            label: "Email",
            hint: "Enter your email",
            controller: _emailController,
            keyboardType: TextInputType.emailAddress,
            textInputAction: TextInputAction.next,
          ),
          const SizedBox(height: 16),

          // Password Field
          _buildSoftInputField(
            label: "Password",
            hint: "••••••••",
            controller: _passwordController,
            obscureText: _obscurePassword,
            textInputAction: TextInputAction.done,
            onSubmitted: (_) => _handleSubmit(),
            suffix: IconButton(
              icon: Icon(
                _obscurePassword ? Icons.visibility_off_outlined : Icons.visibility_outlined,
                color: AppTheme.textMuted,
                size: 20,
              ),
              onPressed: () {
                setState(() {
                  _obscurePassword = !_obscurePassword;
                });
              },
            ),
          ),

          // Confirm Password Field (Sign Up only)
          if (isSignUp) ...[
            const SizedBox(height: 16),
            _buildSoftInputField(
              label: "Confirm password",
              hint: "Type it again",
              controller: _confirmPasswordController,
              obscureText: _obscurePassword,
              textInputAction: TextInputAction.done,
              onSubmitted: (_) => _handleSubmit(),
            ),
          ],

          // Forgot Password Link (right-aligned like reference)
          if (!isSignUp) ...[
            const SizedBox(height: 12),
            Align(
              alignment: Alignment.centerRight,
              child: GestureDetector(
                onTap: _showForgotPasswordDialog,
                child: Text(
                  "Forgot password?",
                  style: TextStyle(
                    color: AppTheme.textSecondary,
                    fontSize: 13,
                    fontWeight: FontWeight.w500,
                  ),
                ),
              ),
            ),
          ],

          const SizedBox(height: 20),

          // Signature Warm-Ivory Pill CTA with Burnt-Copper Circle Arrow
          GestureDetector(
            onTap: widget.state.isAuthLoading ? null : _handleSubmit,
            child: Container(
              width: double.infinity,
              height: 58,
              padding: const EdgeInsets.fromLTRB(24, 6, 8, 6),
              decoration: BoxDecoration(
                color: AppTheme.cream,
                borderRadius: BorderRadius.circular(999),
              ),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(
                    isSignUp ? "Create account" : "Log in",
                    style: const TextStyle(
                      color: AppTheme.ink,
                      fontSize: 16,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                  Container(
                    width: 44,
                    height: 44,
                    decoration: const BoxDecoration(
                      color: AppTheme.accentLime,
                      shape: BoxShape.circle,
                    ),
                    child: widget.state.isAuthLoading
                        ? const Padding(
                            padding: EdgeInsets.all(12),
                            child: CircularProgressIndicator(strokeWidth: 2, color: AppTheme.ink),
                          )
                        : const Icon(Icons.north_east_rounded, size: 20, color: AppTheme.ink),
                  ),
                ],
              ),
            ),
          ),

          const SizedBox(height: 18),

          // Copper-Rose Gradient Face ID Banner (real WebAuthn Face ID -> real account)
          GestureDetector(
            onTap: widget.state.isAuthLoading ? null : _handleFaceIdSignIn,
            child: Container(
              width: double.infinity,
              padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 18),
              decoration: BoxDecoration(
                gradient: const LinearGradient(
                  begin: Alignment.topLeft,
                  end: Alignment.bottomRight,
                  colors: [Color(0xFFC46B5C), Color(0xFFE88B42)],
                ),
                borderRadius: BorderRadius.circular(24),
              ),
              child: Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          "Continue with Face ID",
                          style: TextStyle(
                            color: AppTheme.ink,
                            fontSize: 18,
                            fontWeight: FontWeight.w700,
                            letterSpacing: -0.4,
                          ),
                        ),
                        const SizedBox(height: 2),
                        Text(
                          "Skip the password next time",
                          style: TextStyle(
                            color: AppTheme.ink.withValues(alpha: 0.72),
                            fontSize: 12.5,
                            fontWeight: FontWeight.w500,
                          ),
                        ),
                      ],
                    ),
                  ),
                  const Icon(Icons.center_focus_weak_rounded, size: 28, color: AppTheme.ink),
                ],
              ),
            ),
          ),

          const SizedBox(height: 14),

          // Footer Toggle Link
          Wrap(
            alignment: WrapAlignment.center,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              Text(
                isSignUp ? "Already have an account? " : "Don't have an account? ",
                style: TextStyle(
                  color: AppTheme.textMuted,
                  fontSize: 13.5,
                ),
              ),
              GestureDetector(
                onTap: () {
                  setState(() {
                    _currentView = isSignUp ? AuthView.signIn : AuthView.signUp;
                    widget.state.clearAuthError();
                    _formErrorWhere = null;
                    _formErrorWhy = null;
                  });
                },
                child: Text(
                  isSignUp ? "Log in" : "Sign up",
                  style: TextStyle(
                    color: AppTheme.isDark ? Colors.white : Colors.black,
                    fontSize: 13.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildSoftInputField({
    required String label,
    required String hint,
    required TextEditingController controller,
    TextInputType keyboardType = TextInputType.text,
    TextInputAction textInputAction = TextInputAction.next,
    bool obscureText = false,
    Widget? suffix,
    void Function(String)? onSubmitted,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label,
          style: TextStyle(
            color: AppTheme.textSecondary,
            fontSize: 13,
            fontWeight: FontWeight.w600,
          ),
        ),
        const SizedBox(height: 8),
        TextField(
          controller: controller,
          keyboardType: keyboardType,
          textInputAction: textInputAction,
          obscureText: obscureText,
          onSubmitted: onSubmitted,
          style: TextStyle(
            color: AppTheme.textPrimary,
            fontSize: 14.5,
            fontWeight: FontWeight.w500,
          ),
          decoration: InputDecoration(
            isDense: true,
            filled: true,
            fillColor: AppTheme.surface,
            hintText: hint,
            hintStyle: TextStyle(
              color: AppTheme.textMuted,
              fontSize: 14,
            ),
            contentPadding: const EdgeInsets.symmetric(horizontal: 20, vertical: 15),
            border: OutlineInputBorder(
              borderRadius: BorderRadius.circular(999),
              borderSide: BorderSide(color: AppTheme.surfaceBorder),
            ),
            enabledBorder: OutlineInputBorder(
              borderRadius: BorderRadius.circular(999),
              borderSide: BorderSide(color: AppTheme.surfaceBorder),
            ),
            focusedBorder: OutlineInputBorder(
              borderRadius: BorderRadius.circular(999),
              borderSide: const BorderSide(color: AppTheme.accentLime, width: 1.2),
            ),
            suffixIcon: suffix,
            suffixIconConstraints: const BoxConstraints(minWidth: 44, minHeight: 44),
          ),
        ),
      ],
    );
  }


}

// ---------------------------------------------------------------------------
// Full-screen Forgot Password Bottom Sheet (premium 3-step flow)
// ---------------------------------------------------------------------------
class _ForgotPasswordSheet extends StatefulWidget {
  final String initialEmail;
  final FinanceState state;
  final void Function(String email) onSuccess;
  final int initialStep;

  const _ForgotPasswordSheet({
    required this.initialEmail,
    required this.state,
    required this.onSuccess,
    this.initialStep = 1,
  });

  @override
  State<_ForgotPasswordSheet> createState() => _ForgotPasswordSheetState();
}

class _ForgotPasswordSheetState extends State<_ForgotPasswordSheet> {
  late final TextEditingController _emailCtrl;
  final _codeCtrl = TextEditingController();
  final _newPassCtrl = TextEditingController();
  final _confirmPassCtrl = TextEditingController();

  late int _step; // 1: Email, 2: OTP, 3: New Password, 4: Success
  String _generatedCode = '';
  String? _errorMessage;
  bool _isLoading = false;
  bool _obscureNew = true;
  bool _obscureConfirm = true;

  @override
  void initState() {
    super.initState();
    _step = widget.initialStep;
    _emailCtrl = TextEditingController(text: widget.initialEmail);
  }

  @override
  void dispose() {
    _emailCtrl.dispose();
    _codeCtrl.dispose();
    _newPassCtrl.dispose();
    _confirmPassCtrl.dispose();
    super.dispose();
  }

  Future<void> _sendCode() async {
    final email = _emailCtrl.text.trim();
    if (email.isEmpty || !email.contains('@') || !email.contains('.')) {
      setState(() => _errorMessage = 'Please enter a valid email address.');
      return;
    }
    setState(() { _isLoading = true; _errorMessage = null; });

    try {
      final code = await widget.state.requestPasswordResetCode(email);
      if (!mounted) return;
      setState(() {
        _generatedCode = code;
        _step = 2;
        _isLoading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _errorMessage = e.toString().replaceAll('Exception: ', '');
        _isLoading = false;
      });
    }
  }

  Future<void> _verifyCode() async {
    final entered = _codeCtrl.text.trim();
    if (entered.length != 6) {
      setState(() => _errorMessage = 'Please enter your complete 6-digit PIN.');
      return;
    }
    setState(() { _isLoading = true; _errorMessage = null; });

    final verified = await widget.state.verifyPasswordResetPin(
      email: _emailCtrl.text.trim(),
      token: entered,
      expectedCode: _generatedCode,
    );

    if (!mounted) return;

    if (verified) {
      setState(() { _step = 3; _isLoading = false; });
    } else {
      setState(() {
        _isLoading = false;
        _errorMessage = 'Invalid PIN. Check your inbox and try again.';
      });
    }
  }

  Future<void> _submitNewPassword() async {
    final newPass = _newPassCtrl.text;
    final confirmPass = _confirmPassCtrl.text;

    if (newPass.length < 6) {
      setState(() => _errorMessage = 'Password must be at least 6 characters.');
      return;
    }
    if (newPass != confirmPass) {
      setState(() => _errorMessage = 'Passwords do not match.');
      return;
    }

    setState(() { _isLoading = true; _errorMessage = null; });

    final success = await widget.state.resetPasswordWithVerification(newPassword: newPass);
    if (!mounted) return;

    if (success) {
      widget.onSuccess(_emailCtrl.text.trim());
      setState(() { _step = 4; _isLoading = false; });
      // Auto-close after showing success
      Future.delayed(const Duration(milliseconds: 2200), () {
        if (mounted) Navigator.pop(context);
      });
    } else {
      setState(() {
        _isLoading = false;
        _errorMessage = widget.state.authError ?? 'Failed to update password.';
      });
    }
  }

  String _passwordStrength(String pass) {
    if (pass.isEmpty) return '';
    if (pass.length < 6) return 'Too short';
    int score = 0;
    if (pass.length >= 8) score++;
    if (RegExp(r'[A-Z]').hasMatch(pass)) score++;
    if (RegExp(r'[0-9]').hasMatch(pass)) score++;
    if (RegExp(r'[!@#\$%\^&\*\(\)_\+\-=\[\]\{\};:,\.<>\?/]').hasMatch(pass)) score++;
    if (score <= 1) return 'Weak';
    if (score == 2) return 'Fair';
    if (score == 3) return 'Strong';
    return 'Very Strong';
  }

  Color _strengthColor(String strength) {
    switch (strength) {
      case 'Too short': return const Color(0xFFEF4444);
      case 'Weak': return const Color(0xFFF97316);
      case 'Fair': return const Color(0xFFEAB308);
      case 'Strong': return const Color(0xFF22C55E);
      case 'Very Strong': return const Color(0xFF10B981);
      default: return const Color(0xFFCBD5E1);
    }
  }

  double _strengthProgress(String strength) {
    switch (strength) {
      case 'Too short': return 0.15;
      case 'Weak': return 0.35;
      case 'Fair': return 0.55;
      case 'Strong': return 0.80;
      case 'Very Strong': return 1.0;
      default: return 0.0;
    }
  }

  @override
  Widget build(BuildContext context) {
    final bottomPadding = MediaQuery.paddingOf(context).bottom;

    return Container(
      constraints: BoxConstraints(
        maxHeight: MediaQuery.of(context).size.height * 0.88,
      ),
      decoration: const BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.vertical(top: Radius.circular(28)),
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // Drag handle
          Center(
            child: Container(
              margin: const EdgeInsets.only(top: 12, bottom: 6),
              width: 40,
              height: 4,
              decoration: BoxDecoration(
                color: const Color(0xFFE2E8F0),
                borderRadius: BorderRadius.circular(2),
              ),
            ),
          ),

          // Header with close button
          Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 16, 0),
            child: Row(
              children: [
                const Expanded(
                  child: Text(
                    'Reset Password',
                    style: TextStyle(
                      color: Color(0xFF1E293B),
                      fontSize: 20,
                      fontWeight: FontWeight.w800,
                      letterSpacing: -0.4,
                    ),
                  ),
                ),
                IconButton(
                  icon: const Icon(Icons.close_rounded, color: Color(0xFF94A3B8), size: 24),
                  onPressed: () => Navigator.pop(context),
                ),
              ],
            ),
          ),

          // Step progress indicator
          if (_step <= 3) ...[
            Padding(
              padding: const EdgeInsets.fromLTRB(24, 12, 24, 0),
              child: _buildStepIndicator(),
            ),
          ],

          const SizedBox(height: 8),

          // Scrollable content
          Flexible(
            child: SingleChildScrollView(
              physics: const BouncingScrollPhysics(),
              padding: EdgeInsets.fromLTRB(24, 12, 24, 24 + bottomPadding),
              child: AnimatedSwitcher(
                duration: const Duration(milliseconds: 260),
                switchInCurve: Curves.easeOutCubic,
                transitionBuilder: (child, animation) {
                  return FadeTransition(
                    opacity: animation,
                    child: SlideTransition(
                      position: Tween<Offset>(
                        begin: const Offset(0.04, 0),
                        end: Offset.zero,
                      ).animate(animation),
                      child: child,
                    ),
                  );
                },
                child: _step == 1
                    ? _buildStep1(key: const ValueKey('step1'))
                    : _step == 2
                        ? _buildStep2(key: const ValueKey('step2'))
                        : _step == 3
                            ? _buildStep3(key: const ValueKey('step3'))
                            : _buildSuccessScreen(key: const ValueKey('step4')),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildStepIndicator() {
    return Row(
      children: [
        for (int i = 1; i <= 3; i++) ...[
          _buildStepDot(i),
          if (i < 3) _buildStepLine(i),
        ],
      ],
    );
  }

  Widget _buildStepDot(int step) {
    final isActive = _step >= step;
    final isCurrent = _step == step;

    return AnimatedContainer(
      duration: const Duration(milliseconds: 250),
      curve: Curves.easeOutCubic,
      width: isCurrent ? 32 : 28,
      height: isCurrent ? 32 : 28,
      decoration: BoxDecoration(
        shape: BoxShape.circle,
        color: isActive ? const Color(0xFF355FE5) : const Color(0xFFF1F5F9),
        border: Border.all(
          color: isActive ? const Color(0xFF355FE5) : const Color(0xFFE2E8F0),
          width: isCurrent ? 2.5 : 1.5,
        ),
        boxShadow: isCurrent
            ? [
                BoxShadow(
                  color: const Color(0xFF355FE5).withValues(alpha: 0.25),
                  blurRadius: 10,
                  offset: const Offset(0, 3),
                ),
              ]
            : null,
      ),
      child: Center(
        child: isActive && _step > step
            ? const Icon(Icons.check_rounded, color: Colors.white, size: 16)
            : Text(
                '$step',
                style: TextStyle(
                  color: isActive ? Colors.white : const Color(0xFF94A3B8),
                  fontSize: 12,
                  fontWeight: FontWeight.w700,
                ),
              ),
      ),
    );
  }

  Widget _buildStepLine(int step) {
    final isCompleted = _step > step;
    return Expanded(
      child: AnimatedContainer(
        duration: const Duration(milliseconds: 300),
        height: 2.5,
        margin: const EdgeInsets.symmetric(horizontal: 8),
        decoration: BoxDecoration(
          color: isCompleted ? const Color(0xFF355FE5) : const Color(0xFFE2E8F0),
          borderRadius: BorderRadius.circular(2),
        ),
      ),
    );
  }

  // ── Step 1: Enter Email ───────────────────────────
  Widget _buildStep1({required Key key}) {
    return Column(
      key: key,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Hero Icon
        Center(
          child: Container(
            width: 72,
            height: 72,
            decoration: BoxDecoration(
              color: const Color(0xFF355FE5).withValues(alpha: 0.08),
              shape: BoxShape.circle,
            ),
            child: const Icon(Icons.email_outlined, color: Color(0xFF355FE5), size: 34),
          ),
        ),
        const SizedBox(height: 20),

        const Center(
          child: Text(
            'Enter Your Email',
            style: TextStyle(
              color: Color(0xFF1E293B),
              fontSize: 18,
              fontWeight: FontWeight.w700,
            ),
          ),
        ),
        const SizedBox(height: 8),
        const Center(
          child: Text(
            'We\'ll send a 6-digit security PIN to\nverify your identity.',
            textAlign: TextAlign.center,
            style: TextStyle(color: Color(0xFF64748B), fontSize: 13, height: 1.5),
          ),
        ),
        const SizedBox(height: 24),

        if (_errorMessage != null) ...[
          _buildErrorBanner(),
          const SizedBox(height: 16),
        ],

        // Email input
        _buildSheetInput(
          controller: _emailCtrl,
          label: 'Email Address',
          hint: 'name@domain.com',
          icon: Icons.alternate_email_rounded,
          keyboardType: TextInputType.emailAddress,
          onSubmitted: (_) => _sendCode(),
        ),
        const SizedBox(height: 24),

        _buildPrimaryButton(
          label: 'Send Security PIN',
          icon: Icons.send_rounded,
          onPressed: _sendCode,
        ),
      ],
    );
  }

  // ── Step 2: Enter OTP ─────────────────────────────
  Widget _buildStep2({required Key key}) {
    return Column(
      key: key,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Hero Icon
        Center(
          child: Container(
            width: 72,
            height: 72,
            decoration: BoxDecoration(
              color: const Color(0xFF355FE5).withValues(alpha: 0.08),
              shape: BoxShape.circle,
            ),
            child: const Icon(Icons.pin_outlined, color: Color(0xFF355FE5), size: 34),
          ),
        ),
        const SizedBox(height: 20),

        const Center(
          child: Text(
            'Verify Your Identity',
            style: TextStyle(
              color: Color(0xFF1E293B),
              fontSize: 18,
              fontWeight: FontWeight.w700,
            ),
          ),
        ),
        const SizedBox(height: 8),
        Center(
          child: RichText(
            textAlign: TextAlign.center,
            text: TextSpan(
              style: const TextStyle(color: Color(0xFF64748B), fontSize: 13, height: 1.5),
              children: [
                const TextSpan(text: 'Enter the 6-digit PIN sent to\n'),
                TextSpan(
                  text: _emailCtrl.text.trim(),
                  style: const TextStyle(
                    color: Color(0xFF355FE5),
                    fontWeight: FontWeight.w600,
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 20),

        if (_errorMessage != null) ...[
          _buildErrorBanner(),
          const SizedBox(height: 16),
        ],

        // 6-Digit OTP Input
        BluppBoxedOtpInput(
          key: const ValueKey('forgot_otp_6'),
          length: 6,
          onChanged: (code) {
            _codeCtrl.text = code;
          },
          onCompleted: (code) {
            _codeCtrl.text = code;
            _verifyCode();
          },
        ),
        const SizedBox(height: 20),

        // Actions row
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            TextButton.icon(
              onPressed: () {
                setState(() {
                  _step = 1;
                  _errorMessage = null;
                });
              },
              icon: const Icon(Icons.arrow_back_rounded, size: 16, color: Color(0xFF94A3B8)),
              label: const Text(
                'Change Email',
                style: TextStyle(color: Color(0xFF94A3B8), fontSize: 13),
              ),
            ),
            TextButton.icon(
              onPressed: _isLoading ? null : _sendCode,
              icon: const Icon(Icons.refresh_rounded, size: 16, color: Color(0xFF355FE5)),
              label: const Text(
                'Resend PIN',
                style: TextStyle(color: Color(0xFF355FE5), fontSize: 13, fontWeight: FontWeight.w600),
              ),
            ),
          ],
        ),

        const SizedBox(height: 16),

        _buildPrimaryButton(
          label: 'Verify PIN',
          icon: Icons.verified_user_outlined,
          onPressed: _verifyCode,
        ),

        const SizedBox(height: 16),

        // Helper tip card if email has link instead of code
        Container(
          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
          decoration: BoxDecoration(
            color: const Color(0xFFF8FAFC),
            borderRadius: BorderRadius.circular(12),
            border: Border.all(color: const Color(0xFFE2E8F0)),
          ),
          child: const Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(Icons.info_outline_rounded, size: 16, color: Color(0xFF64748B)),
              SizedBox(width: 8),
              Expanded(
                child: Text(
                  'Password reset emails are delivered from bluppbluppfinance@gmail.com. Check your inbox or spam folder if not visible immediately.',
                  style: TextStyle(
                    fontSize: 12,
                    color: Color(0xFF64748B),
                    height: 1.4,
                  ),
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  // ── Step 3: New Password ──────────────────────────
  Widget _buildStep3({required Key key}) {
    final strength = _passwordStrength(_newPassCtrl.text);

    return Column(
      key: key,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        // Hero Icon
        Center(
          child: Container(
            width: 72,
            height: 72,
            decoration: BoxDecoration(
              color: const Color(0xFF10B981).withValues(alpha: 0.10),
              shape: BoxShape.circle,
            ),
            child: const Icon(Icons.lock_open_rounded, color: Color(0xFF10B981), size: 34),
          ),
        ),
        const SizedBox(height: 20),

        const Center(
          child: Text(
            'Create New Password',
            style: TextStyle(
              color: Color(0xFF1E293B),
              fontSize: 18,
              fontWeight: FontWeight.w700,
            ),
          ),
        ),
        const SizedBox(height: 8),
        const Center(
          child: Text(
            'Your identity is verified! Set a strong\nnew password for your account.',
            textAlign: TextAlign.center,
            style: TextStyle(color: Color(0xFF64748B), fontSize: 13, height: 1.5),
          ),
        ),
        const SizedBox(height: 24),

        if (_errorMessage != null) ...[
          _buildErrorBanner(),
          const SizedBox(height: 16),
        ],

        // New Password
        _buildSheetInput(
          controller: _newPassCtrl,
          label: 'New Password',
          hint: 'Enter new password',
          icon: Icons.lock_outline_rounded,
          obscureText: _obscureNew,
          suffix: IconButton(
            icon: Icon(
              _obscureNew ? Icons.visibility_off_outlined : Icons.visibility_outlined,
              color: const Color(0xFF94A3B8), size: 19,
            ),
            onPressed: () => setState(() => _obscureNew = !_obscureNew),
          ),
          onChanged: (_) => setState(() {}),
        ),

        // Password strength bar
        if (_newPassCtrl.text.isNotEmpty) ...[
          const SizedBox(height: 10),
          Row(
            children: [
              Expanded(
                child: ClipRRect(
                  borderRadius: BorderRadius.circular(4),
                  child: AnimatedContainer(
                    duration: const Duration(milliseconds: 200),
                    height: 4,
                    child: LinearProgressIndicator(
                      value: _strengthProgress(strength),
                      backgroundColor: const Color(0xFFE2E8F0),
                      valueColor: AlwaysStoppedAnimation(_strengthColor(strength)),
                    ),
                  ),
                ),
              ),
              const SizedBox(width: 12),
              Text(
                strength,
                style: TextStyle(
                  color: _strengthColor(strength),
                  fontSize: 11,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          ),
        ],

        const SizedBox(height: 16),

        // Confirm Password
        _buildSheetInput(
          controller: _confirmPassCtrl,
          label: 'Confirm Password',
          hint: 'Re-enter new password',
          icon: Icons.lock_outline_rounded,
          obscureText: _obscureConfirm,
          onSubmitted: (_) => _submitNewPassword(),
          suffix: IconButton(
            icon: Icon(
              _obscureConfirm ? Icons.visibility_off_outlined : Icons.visibility_outlined,
              color: const Color(0xFF94A3B8), size: 19,
            ),
            onPressed: () => setState(() => _obscureConfirm = !_obscureConfirm),
          ),
        ),

        const SizedBox(height: 24),

        _buildPrimaryButton(
          label: 'Update Password',
          icon: Icons.check_circle_outline_rounded,
          onPressed: _submitNewPassword,
        ),
      ],
    );
  }

  // ── Step 4: Success ───────────────────────────────
  Widget _buildSuccessScreen({required Key key}) {
    return Column(
      key: key,
      children: [
        const SizedBox(height: 24),

        // Animated success icon
        TweenAnimationBuilder<double>(
          tween: Tween(begin: 0.0, end: 1.0),
          duration: const Duration(milliseconds: 600),
          curve: Curves.elasticOut,
          builder: (context, value, child) {
            return Transform.scale(
              scale: value,
              child: child,
            );
          },
          child: Container(
            width: 88,
            height: 88,
            decoration: BoxDecoration(
              color: const Color(0xFF10B981).withValues(alpha: 0.12),
              shape: BoxShape.circle,
            ),
            child: const Icon(
              Icons.check_circle_rounded,
              color: Color(0xFF10B981),
              size: 52,
            ),
          ),
        ),
        const SizedBox(height: 24),

        const Text(
          'Password Updated!',
          style: TextStyle(
            color: Color(0xFF1E293B),
            fontSize: 22,
            fontWeight: FontWeight.w800,
          ),
        ),
        const SizedBox(height: 10),
        const Text(
          'Your password has been successfully changed.\nYou can now sign in with your new credentials.',
          textAlign: TextAlign.center,
          style: TextStyle(color: Color(0xFF64748B), fontSize: 14, height: 1.5),
        ),

        const SizedBox(height: 32),

        SizedBox(
          height: 50,
          width: double.infinity,
          child: ElevatedButton(
            style: ElevatedButton.styleFrom(
              backgroundColor: const Color(0xFF10B981),
              foregroundColor: Colors.white,
              elevation: 0,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
            ),
            onPressed: () => Navigator.pop(context),
            child: const Text(
              'Back to Sign In',
              style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
            ),
          ),
        ),
      ],
    );
  }

  // ── Shared widgets ────────────────────────────────

  Widget _buildErrorBanner() {
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: const Color(0xFFFEF2F2),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: const Color(0xFFFECACA), width: 1),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          const Icon(Icons.error_outline_rounded, color: Color(0xFFEF4444), size: 20),
          const SizedBox(width: 10),
          Expanded(
            child: Text(
              _errorMessage!,
              style: const TextStyle(
                color: Color(0xFFDC2626),
                fontSize: 13,
                fontWeight: FontWeight.w500,
                height: 1.4,
              ),
            ),
          ),
          GestureDetector(
            onTap: () => setState(() => _errorMessage = null),
            child: const Icon(Icons.close_rounded, color: Color(0xFFFCA5A5), size: 18),
          ),
        ],
      ),
    );
  }

  Widget _buildSheetInput({
    required TextEditingController controller,
    required String label,
    required String hint,
    required IconData icon,
    TextInputType keyboardType = TextInputType.text,
    bool obscureText = false,
    Widget? suffix,
    void Function(String)? onSubmitted,
    void Function(String)? onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label,
          style: const TextStyle(
            color: Color(0xFF475569),
            fontSize: 13,
            fontWeight: FontWeight.w600,
          ),
        ),
        const SizedBox(height: 8),
        TextField(
          controller: controller,
          keyboardType: keyboardType,
          obscureText: obscureText,
          onSubmitted: onSubmitted,
          onChanged: onChanged,
          style: const TextStyle(
            color: Color(0xFF1E293B),
            fontSize: 15,
            fontWeight: FontWeight.w500,
          ),
          decoration: InputDecoration(
            filled: true,
            fillColor: const Color(0xFFF8FAFC),
            hintText: hint,
            hintStyle: const TextStyle(color: Color(0xFFCBD5E1), fontSize: 14),
            prefixIcon: Icon(icon, color: const Color(0xFF94A3B8), size: 20),
            suffixIcon: suffix,
            contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 16),
            border: OutlineInputBorder(
              borderRadius: BorderRadius.circular(14),
              borderSide: const BorderSide(color: Color(0xFFE2E8F0)),
            ),
            enabledBorder: OutlineInputBorder(
              borderRadius: BorderRadius.circular(14),
              borderSide: const BorderSide(color: Color(0xFFE2E8F0)),
            ),
            focusedBorder: OutlineInputBorder(
              borderRadius: BorderRadius.circular(14),
              borderSide: const BorderSide(color: Color(0xFF355FE5), width: 1.5),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildPrimaryButton({
    required String label,
    required IconData icon,
    required VoidCallback onPressed,
  }) {
    return SizedBox(
      height: 52,
      width: double.infinity,
      child: ElevatedButton(
        style: ElevatedButton.styleFrom(
          backgroundColor: const Color(0xFF355FE5),
          foregroundColor: Colors.white,
          elevation: 0,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
        ),
        onPressed: _isLoading ? null : onPressed,
        child: _isLoading
            ? const SizedBox(
                width: 22,
                height: 22,
                child: CircularProgressIndicator(strokeWidth: 2.2, color: Colors.white),
              )
            : Row(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Text(
                    label,
                    style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
                  ),
                  const SizedBox(width: 8),
                  Icon(icon, size: 18),
                ],
              ),
      ),
    );
  }
}

// ---------------------------------------------------------------------------
// Sign-up Email Verification Bottom Sheet (OTP entry)
// ---------------------------------------------------------------------------
class _SignUpVerificationSheet extends StatefulWidget {
  final String email;
  final String? name;
  final FinanceState state;

  const _SignUpVerificationSheet({
    required this.email,
    this.name,
    required this.state,
  });

  @override
  State<_SignUpVerificationSheet> createState() => _SignUpVerificationSheetState();
}

class _SignUpVerificationSheetState extends State<_SignUpVerificationSheet> {
  final _codeCtrl = TextEditingController();
  bool _isLoading = false;
  String? _errorMessage;
  bool _isSuccess = false;

  @override
  void dispose() {
    _codeCtrl.dispose();
    super.dispose();
  }

  Future<void> _verify() async {
    final entered = _codeCtrl.text.trim();
    if (entered.length != 6) {
      setState(() => _errorMessage = 'Please enter your complete 6-digit verification code.');
      return;
    }

    setState(() {
      _isLoading = true;
      _errorMessage = null;
    });

    final success = await widget.state.verifySignUpCode(
      email: widget.email,
      token: entered,
      name: widget.name,
    );

    if (!mounted) return;

    if (success) {
      setState(() {
        _isSuccess = true;
        _isLoading = false;
      });
      Future.delayed(const Duration(milliseconds: 1200), () {
        if (mounted) Navigator.pop(context);
      });
    } else {
      setState(() {
        _isLoading = false;
        _errorMessage = widget.state.authError ?? 'Invalid verification code. Please check your inbox and try again.';
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final bottomPadding = MediaQuery.paddingOf(context).bottom;

    return Container(
      constraints: BoxConstraints(
        maxHeight: MediaQuery.of(context).size.height * 0.88,
      ),
      decoration: const BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.vertical(top: Radius.circular(28)),
      ),
      padding: EdgeInsets.fromLTRB(24, 16, 24, bottomPadding + 24),
      child: _isSuccess
          ? Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                const SizedBox(height: 32),
                Container(
                  width: 80,
                  height: 80,
                  decoration: const BoxDecoration(
                    color: Color(0xFFDCFCE7),
                    shape: BoxShape.circle,
                  ),
                  child: const Icon(Icons.check_rounded, color: Color(0xFF16A34A), size: 48),
                ),
                const SizedBox(height: 20),
                const Text(
                  'Email Verified!',
                  style: TextStyle(fontSize: 22, fontWeight: FontWeight.w700, color: Color(0xFF1E293B)),
                ),
                const SizedBox(height: 8),
                const Text(
                  'Welcome to Blupp AI Finance. Opening your dashboard...',
                  textAlign: TextAlign.center,
                  style: TextStyle(fontSize: 14, color: Color(0xFF64748B)),
                ),
                const SizedBox(height: 32),
              ],
            )
          : SingleChildScrollView(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Center(
                    child: Container(
                      width: 40,
                      height: 4,
                      decoration: BoxDecoration(
                        color: const Color(0xFFE2E8F0),
                        borderRadius: BorderRadius.circular(2),
                      ),
                    ),
                  ),
                  const SizedBox(height: 24),

                  Center(
                    child: Container(
                      width: 72,
                      height: 72,
                      decoration: BoxDecoration(
                        color: const Color(0xFF355FE5).withValues(alpha: 0.08),
                        shape: BoxShape.circle,
                      ),
                      child: const Icon(Icons.mark_email_read_outlined, color: Color(0xFF355FE5), size: 34),
                    ),
                  ),
                  const SizedBox(height: 20),

                  const Center(
                    child: Text(
                      'Verify Your Email',
                      style: TextStyle(color: Color(0xFF1E293B), fontSize: 20, fontWeight: FontWeight.w700),
                    ),
                  ),
                  const SizedBox(height: 8),
                  Center(
                    child: RichText(
                      textAlign: TextAlign.center,
                      text: TextSpan(
                        style: const TextStyle(color: Color(0xFF64748B), fontSize: 13, height: 1.5),
                        children: [
                          const TextSpan(text: 'We sent a 6-digit verification code from\n'),
                          const TextSpan(
                            text: 'bluppbluppfinance@gmail.com\n',
                            style: TextStyle(color: Color(0xFF10B981), fontWeight: FontWeight.w600),
                          ),
                          const TextSpan(text: 'to '),
                          TextSpan(
                            text: widget.email,
                            style: const TextStyle(color: Color(0xFF355FE5), fontWeight: FontWeight.w600),
                          ),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(height: 20),

                  if (_errorMessage != null) ...[
                    Container(
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: const Color(0xFFFEE2E2),
                        borderRadius: BorderRadius.circular(10),
                        border: Border.all(color: const Color(0xFFFCA5A5)),
                      ),
                      child: Row(
                        children: [
                          const Icon(Icons.error_outline_rounded, color: Color(0xFFDC2626), size: 18),
                          const SizedBox(width: 8),
                          Expanded(
                            child: Text(
                              _errorMessage!,
                              style: const TextStyle(color: Color(0xFFDC2626), fontSize: 13, fontWeight: FontWeight.w500),
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),
                  ],

                  // 6-Digit OTP Input
                  BluppBoxedOtpInput(
                    key: const ValueKey('signup_otp_6'),
                    length: 6,
                    onChanged: (code) {
                      _codeCtrl.text = code;
                    },
                    onCompleted: (code) {
                      _codeCtrl.text = code;
                      _verify();
                    },
                  ),
                  const SizedBox(height: 24),

                  SizedBox(
                    width: double.infinity,
                    height: 52,
                    child: ElevatedButton(
                      onPressed: _isLoading ? null : _verify,
                      style: ElevatedButton.styleFrom(
                        backgroundColor: const Color(0xFF355FE5),
                        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                        elevation: 0,
                      ),
                      child: _isLoading
                          ? const SizedBox(
                              width: 22,
                              height: 22,
                              child: CircularProgressIndicator(color: Colors.white, strokeWidth: 2.5),
                            )
                          : const Text(
                              'Verify & Complete Signup',
                              style: TextStyle(color: Colors.white, fontSize: 16, fontWeight: FontWeight.w700),
                            ),
                    ),
                  ),
                  const SizedBox(height: 16),

                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                    decoration: BoxDecoration(
                      color: const Color(0xFFF8FAFC),
                      borderRadius: BorderRadius.circular(12),
                      border: Border.all(color: const Color(0xFFE2E8F0)),
                    ),
                    child: const Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Icon(Icons.info_outline_rounded, size: 16, color: Color(0xFF64748B)),
                        SizedBox(width: 8),
                        Expanded(
                          child: Text(
                            'Codes are delivered from bluppbluppfinance@gmail.com. If not visible in your inbox within a minute, please check your Spam/Junk folder.',
                            style: TextStyle(fontSize: 12, color: Color(0xFF64748B), height: 1.4),
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
    );
  }
}
