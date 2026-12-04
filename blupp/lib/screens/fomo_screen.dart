import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../models/finance_state.dart';
import '../services/gemini_service.dart';
import '../theme/app_theme.dart';
import '../widgets/gemini_api_key_dialog.dart';

class _KamaliaMsg {
  final bool isUser;
  final String text;
  final String? item;
  final double? price;
  final List<String> choices;

  const _KamaliaMsg({
    required this.isUser,
    required this.text,
    this.item,
    this.price,
    this.choices = const [],
  });
}

/// Chat-based Spending Check led by Professor Kamalia (Cat Professor).
class FomoScreen extends StatefulWidget {
  final FinanceState state;

  const FomoScreen({super.key, required this.state});

  @override
  State<FomoScreen> createState() => _FomoScreenState();
}

class _FomoScreenState extends State<FomoScreen> {
  final TextEditingController _inputController = TextEditingController();
  final ScrollController _scrollController = ScrollController();
  final List<_KamaliaMsg> _messages = [];
  final List<Map<String, dynamic>> _history = [];

  bool _isTyping = false;
  String? _activeItem;
  double? _activePrice;

  @override
  void initState() {
    super.initState();
    GeminiService.instance.addListener(_onGeminiUpdate);
    final left = AppTheme.formatCurrency(widget.state.spendingBalanceLeft);
    _messages.add(
      _KamaliaMsg(
        isUser: false,
        text:
            "Hi, I'm Kamalia. Take a deep breath—you're in a safe space here.\n\n"
            "You have $left left in your budget this month. Whenever you're tempted to buy something, or if you're just feeling stressed, overwhelmed, or want to talk through what's on your mind, I'm here to listen.",
        choices: const [
          'Coffee RM18',
          "I'm feeling stressed today",
          'Should I buy RM480 shoes?',
        ],
      ),
    );
  }

  @override
  void dispose() {
    GeminiService.instance.removeListener(_onGeminiUpdate);
    _inputController.dispose();
    _scrollController.dispose();
    super.dispose();
  }

  void _onGeminiUpdate() {
    if (mounted) setState(() {});
  }

  void _scrollToBottom() {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (_scrollController.hasClients) {
        _scrollController.animateTo(
          _scrollController.position.maxScrollExtent,
          duration: const Duration(milliseconds: 280),
          curve: AppTheme.easeOut,
        );
      }
    });
  }

  Future<void> _sendMessage([String? preset]) async {
    final text = (preset ?? _inputController.text).trim();
    if (text.isEmpty || _isTyping) return;

    HapticFeedback.selectionClick();
    if (preset == null) _inputController.clear();

    setState(() {
      _messages.add(_KamaliaMsg(isUser: true, text: text));
      _history.add({'role': 'user', 'text': text});
      _isTyping = true;
    });
    _scrollToBottom();

    try {
      final res = await GeminiService.instance.generateDevilsAdvocateChat(
        userMessage:
            "[IMPORTANT PERSONA: You are Kamalia, a warm, empathetic, grounded therapist and financial wellness counselor. Always speak like a compassionate therapist—validate the user's feelings, ask gentle reflective questions, and help them explore the emotional root behind their thoughts or spending urges without judgment. Answer ANY question the user asks—whether about life, stress, emotions, or money. If they mention buying something, gently explore what's driving the urge, share calm budget perspective, and offer 2 mindful alternatives. Keep your tone soothing, supportive, and conversational throughout every single reply.] $text",
        state: widget.state,
        currentItem: _activeItem,
        currentPrice: _activePrice,
        conversationHistory: _history,
      );

      if (!mounted) return;
      _activeItem = res.currentItem;
      _activePrice = res.currentPrice;

      final alts = res.suggestedChips.isNotEmpty
          ? res.suggestedChips
          : <String>[
              'Wait 7 days first',
              'Find a 50% cheaper alternative',
              'Invest ${AppTheme.formatCurrency(res.currentPrice)} instead',
            ];

      setState(() {
        _messages.add(
          _KamaliaMsg(
            isUser: false,
            text: res.text,
            item: res.currentItem,
            price: res.currentPrice,
            choices: alts,
          ),
        );
        _history.add({'role': 'assistant', 'text': res.text});
        _isTyping = false;
      });
      _scrollToBottom();
    } catch (_) {
      if (!mounted) return;
      setState(() {
        _messages.add(
          const _KamaliaMsg(
            isUser: false,
            text: "I'm sorry, I lost my train of thought for a moment. Take your time and share that again whenever you're ready.",
          ),
        );
        _isTyping = false;
      });
      _scrollToBottom();
    }
  }

  void _recordSaved(String item, double price, String choiceLabel) {
    HapticFeedback.mediumImpact();
    widget.state.recordFomoAvoidance(
      "$item ($choiceLabel)",
      price,
      'shopping',
      'Saved with Kamalia',
      choiceLabel,
    );
    setState(() {
      _messages.add(
        _KamaliaMsg(
          isUser: false,
          text:
              "That was a really mindful choice. I've logged ${AppTheme.formatCurrency(price)} saved via \"$choiceLabel\". "
              "Notice how it feels to pause and choose what truly supports your peace of mind.",
        ),
      );
    });
    _scrollToBottom();
  }

  void _addToWishlist(String item, double price) {
    HapticFeedback.mediumImpact();
    widget.state.addToWishlist(
      item,
      price,
      'shopping',
      '30-Day Wait with Kamalia',
      'Cool-down period',
    );
    setState(() {
      _messages.add(
        _KamaliaMsg(
          isUser: false,
          text:
              "Noted, and there's no rush at all. I've added \"$item\" (${AppTheme.formatCurrency(price)}) to your 30-day cool-down list. "
              "Giving yourself space to reflect is a healthy step—we can revisit how you feel about it next month.",
        ),
      );
    });
    _scrollToBottom();
  }

  @override
  Widget build(BuildContext context) {
    final hasKey = GeminiService.instance.hasApiKey;
    return Scaffold(
      backgroundColor: AppTheme.background,
      appBar: AppBar(
        backgroundColor: AppTheme.background,
        elevation: 0,
        surfaceTintColor: Colors.transparent,
        titleSpacing: 0,
        title: Row(
          children: [
            Container(
              width: 36,
              height: 36,
              decoration: const BoxDecoration(
                shape: BoxShape.circle,
                color: Colors.white,
              ),
              child: ClipOval(
                child: Transform.scale(
                  scale: 1.48,
                  child: Image.asset(
                    'assets/images/ai_advisor_cat.jpg',
                    fit: BoxFit.cover,
                  ),
                ),
              ),
            ),
            const SizedBox(width: 10),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    "Kamalia",
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 17,
                      fontWeight: FontWeight.w700,
                      letterSpacing: -0.3,
                    ),
                  ),
                  Text(
                    "Cat Professor · Spending Check",
                    style: TextStyle(
                      color: AppTheme.textMuted,
                      fontSize: 11.5,
                      fontWeight: FontWeight.w500,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
        actions: [
          Padding(
            padding: const EdgeInsets.only(right: 16),
            child: InkWell(
              onTap: () => GeminiApiKeyDialog.show(context),
              borderRadius: BorderRadius.circular(16),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                decoration: BoxDecoration(
                  color: hasKey
                      ? AppTheme.accentLime.withValues(alpha: 0.16)
                      : AppTheme.surfaceLight,
                  borderRadius: BorderRadius.circular(16),
                  border: Border.all(
                    color: hasKey
                        ? AppTheme.accentLime.withValues(alpha: 0.45)
                        : AppTheme.surfaceBorder,
                  ),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Icon(
                      Icons.auto_awesome_rounded,
                      size: 14,
                      color: hasKey ? AppTheme.accentLime : AppTheme.textSecondary,
                    ),
                    const SizedBox(width: 6),
                    Text(
                      hasKey ? "Gemini AI" : "AI Key",
                      style: TextStyle(
                        color: hasKey ? AppTheme.accentLime : AppTheme.textSecondary,
                        fontSize: 12,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ],
      ),
      body: Column(
        children: [
          Expanded(
            child: ListView.builder(
              controller: _scrollController,
              physics: const BouncingScrollPhysics(
                parent: AlwaysScrollableScrollPhysics(),
              ),
              padding: const EdgeInsets.fromLTRB(16, 12, 16, 16),
              itemCount: _messages.length + (_isTyping ? 1 : 0),
              itemBuilder: (context, index) {
                if (_isTyping && index == _messages.length) {
                  return _buildTypingBubble();
                }
                return _buildBubble(_messages[index]);
              },
            ),
          ),
          SafeArea(
            top: false,
            child: Container(
              padding: const EdgeInsets.fromLTRB(16, 10, 16, 14),
              decoration: BoxDecoration(
                color: AppTheme.background,
                border: Border(top: BorderSide(color: AppTheme.surfaceBorder.withValues(alpha: 0.6))),
              ),
              child: Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _inputController,
                      textInputAction: TextInputAction.send,
                      onSubmitted: (_) => _sendMessage(),
                      style: TextStyle(color: AppTheme.textPrimary, fontSize: 14),
                      decoration: InputDecoration(
                        hintText: "Ask Kamalia (e.g. AirPods 799)...",
                        hintStyle: TextStyle(color: AppTheme.textMuted, fontSize: 13.5),
                        filled: true,
                        fillColor: AppTheme.surface,
                        contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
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
                      ),
                    ),
                  ),
                  const SizedBox(width: 10),
                  GestureDetector(
                    onTap: () => _sendMessage(),
                    child: Container(
                      width: 44,
                      height: 44,
                      decoration: const BoxDecoration(
                        color: AppTheme.accentLime,
                        shape: BoxShape.circle,
                      ),
                      child: const Icon(
                        Icons.arrow_upward_rounded,
                        color: AppTheme.ink,
                        size: 20,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBubble(_KamaliaMsg msg) {
    if (msg.isUser) {
      return Align(
        alignment: Alignment.centerRight,
        child: Container(
          margin: const EdgeInsets.only(bottom: 14, left: 48),
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
          decoration: BoxDecoration(
            color: AppTheme.accentLime,
            borderRadius: const BorderRadius.only(
              topLeft: Radius.circular(20),
              topRight: Radius.circular(20),
              bottomLeft: Radius.circular(20),
              bottomRight: Radius.circular(6),
            ),
          ),
          child: Text(
            msg.text,
            style: const TextStyle(
              color: AppTheme.ink,
              fontSize: 13.5,
              fontWeight: FontWeight.w600,
              height: 1.4,
            ),
          ),
        ),
      );
    }

    return Padding(
      padding: const EdgeInsets.only(bottom: 16, right: 24),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 30,
            height: 30,
            margin: const EdgeInsets.only(top: 2),
            decoration: const BoxDecoration(shape: BoxShape.circle, color: Colors.white),
            child: ClipOval(
              child: Transform.scale(
                scale: 1.48,
                child: Image.asset('assets/images/ai_advisor_cat.jpg', fit: BoxFit.cover),
              ),
            ),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(
                  padding: const EdgeInsets.all(14),
                  decoration: BoxDecoration(
                    color: AppTheme.surface,
                    borderRadius: const BorderRadius.only(
                      topLeft: Radius.circular(6),
                      topRight: Radius.circular(20),
                      bottomLeft: Radius.circular(20),
                      bottomRight: Radius.circular(20),
                    ),
                    border: Border.all(color: AppTheme.surfaceBorder.withValues(alpha: 0.7)),
                  ),
                  child: Text(
                    msg.text,
                    style: TextStyle(
                      color: AppTheme.textPrimary,
                      fontSize: 13.5,
                      height: 1.45,
                    ),
                  ),
                ),
                if (msg.choices.isNotEmpty) ...[
                  const SizedBox(height: 8),
                  Wrap(
                    spacing: 8,
                    runSpacing: 8,
                    children: msg.choices.map((choice) {
                      return GestureDetector(
                        onTap: () {
                          if (msg.item != null && msg.price != null && msg.price! > 0) {
                            _recordSaved(msg.item!, msg.price!, choice);
                          } else {
                            _sendMessage(choice);
                          }
                        },
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
                          decoration: BoxDecoration(
                            color: AppTheme.surfaceLight,
                            borderRadius: BorderRadius.circular(999),
                            border: Border.all(color: AppTheme.accentLime.withValues(alpha: 0.45)),
                          ),
                          child: Text(
                            choice,
                            style: TextStyle(
                              color: AppTheme.textPrimary,
                              fontSize: 12,
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                        ),
                      );
                    }).toList(),
                  ),
                ],
                if (msg.item != null && msg.price != null && msg.price! > 0) ...[
                  const SizedBox(height: 8),
                  Row(
                    children: [
                      GestureDetector(
                        onTap: () => _recordSaved(msg.item!, msg.price!, 'Resisted'),
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
                          decoration: BoxDecoration(
                            color: AppTheme.accentLime,
                            borderRadius: BorderRadius.circular(999),
                          ),
                          child: const Text(
                            "Resist & Save",
                            style: TextStyle(
                              color: AppTheme.ink,
                              fontSize: 11.5,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(width: 8),
                      GestureDetector(
                        onTap: () => _addToWishlist(msg.item!, msg.price!),
                        child: Container(
                          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
                          decoration: BoxDecoration(
                            color: AppTheme.surfaceLight,
                            borderRadius: BorderRadius.circular(999),
                            border: Border.all(color: AppTheme.surfaceBorder),
                          ),
                          child: Text(
                            "30-Day Wait",
                            style: TextStyle(
                              color: AppTheme.textSecondary,
                              fontSize: 11.5,
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildTypingBubble() {
    return Padding(
      padding: const EdgeInsets.only(bottom: 16),
      child: Row(
        children: [
          Container(
            width: 30,
            height: 30,
            decoration: const BoxDecoration(shape: BoxShape.circle, color: Colors.white),
            child: ClipOval(
              child: Transform.scale(
                scale: 1.48,
                child: Image.asset('assets/images/ai_advisor_cat.jpg', fit: BoxFit.cover),
              ),
            ),
          ),
          const SizedBox(width: 10),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            decoration: BoxDecoration(
              color: AppTheme.surface,
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: AppTheme.surfaceBorder.withValues(alpha: 0.7)),
            ),
            child: Text(
              "Kamalia is calculating...",
              style: TextStyle(
                color: AppTheme.textMuted,
                fontSize: 12.5,
                fontStyle: FontStyle.italic,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
