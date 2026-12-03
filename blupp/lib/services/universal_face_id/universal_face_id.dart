import 'face_id_stub.dart' if (dart.library.js_interop) 'face_id_web.dart' as impl;

class UniversalFaceId {
  static Future<bool> authenticate() => impl.authenticateFaceId();
}
