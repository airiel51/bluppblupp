import 'dart:js_interop';

@JS('bluppFaceIdAuth')
external JSPromise<JSBoolean> _bluppFaceIdAuth();

Future<bool> authenticateFaceId() async {
  try {
    final res = await _bluppFaceIdAuth().toDart;
    return res.toDart;
  } catch (_) {
    return false;
  }
}
