import 'dart:convert';
import 'dart:typed_data';
import 'dart:ui' as ui;
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import '../theme/app_theme.dart';

/// Interactive 1:1 circular cropper for profile pictures (zero external deps).
class BluppAvatarCropDialog extends StatefulWidget {
  final Uint8List imageBytes;

  const BluppAvatarCropDialog({super.key, required this.imageBytes});

  static Future<String?> show(BuildContext context, Uint8List imageBytes) {
    return showDialog<String>(
      context: context,
      barrierDismissible: false,
      builder: (_) => BluppAvatarCropDialog(imageBytes: imageBytes),
    );
  }

  @override
  State<BluppAvatarCropDialog> createState() => _BluppAvatarCropDialogState();
}

class _BluppAvatarCropDialogState extends State<BluppAvatarCropDialog> {
  final GlobalKey _cropKey = GlobalKey();
  bool _isSaving = false;

  Future<void> _confirmCrop() async {
    if (_isSaving) return;
    setState(() => _isSaving = true);
    try {
      final boundary = _cropKey.currentContext?.findRenderObject() as RenderRepaintBoundary?;
      if (boundary != null) {
        final image = await boundary.toImage(pixelRatio: 2.0);
        final byteData = await image.toByteData(format: ui.ImageByteFormat.png);
        if (byteData != null && mounted) {
          final b64 = base64Encode(byteData.buffer.asUint8List());
          Navigator.pop(context, b64);
          return;
        }
      }
    } catch (_) {}
    if (mounted) {
      Navigator.pop(context, base64Encode(widget.imageBytes));
    }
  }

  @override
  Widget build(BuildContext context) {
    return Dialog(
      backgroundColor: AppTheme.surface,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(24),
        side: BorderSide(color: AppTheme.surfaceBorder),
      ),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(
              'Adjust Profile Picture',
              style: TextStyle(
                color: AppTheme.textPrimary,
                fontSize: 17,
                fontWeight: FontWeight.w700,
              ),
            ),
            const SizedBox(height: 6),
            Text(
              'Pinch or drag to fit inside the circle',
              style: TextStyle(color: AppTheme.textMuted, fontSize: 12),
            ),
            const SizedBox(height: 18),
            SizedBox(
              width: 240,
              height: 240,
              child: ClipOval(
                child: RepaintBoundary(
                  key: _cropKey,
                  child: Container(
                    color: AppTheme.background,
                    child: InteractiveViewer(
                      minScale: 0.8,
                      maxScale: 4.0,
                      boundaryMargin: const EdgeInsets.all(80),
                      child: Image.memory(
                        widget.imageBytes,
                        fit: BoxFit.cover,
                        width: 240,
                        height: 240,
                      ),
                    ),
                  ),
                ),
              ),
            ),
            const SizedBox(height: 20),
            Row(
              children: [
                Expanded(
                  child: TextButton(
                    onPressed: _isSaving ? null : () => Navigator.pop(context),
                    child: Text('Cancel', style: TextStyle(color: AppTheme.textSecondary)),
                  ),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: ElevatedButton(
                    style: ElevatedButton.styleFrom(
                      backgroundColor: AppTheme.accentLime,
                      foregroundColor: AppTheme.ink,
                      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(999)),
                      elevation: 0,
                    ),
                    onPressed: _isSaving ? null : _confirmCrop,
                    child: Text(
                      _isSaving ? 'Saving...' : 'Use Photo',
                      style: const TextStyle(fontWeight: FontWeight.w700),
                    ),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
