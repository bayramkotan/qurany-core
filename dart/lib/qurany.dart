/// The Qur'an core for Dart and Flutter.
///
/// ```dart
/// final q = Qurany.open('libqurany.so');
/// q.run('ayah.show', {'ref': '2:255', 'meal': 'tr'});
/// ```
///
/// Commands and options have the names they have on the command line; `info.commands` lists them.
/// Commands that start programs, as `audio.play`, only return their answer here.
library;

import 'dart:convert';
import 'dart:ffi';
import 'dart:io';
import 'dart:typed_data';

typedef _CallC = Pointer<Uint8> Function(Pointer<Uint8>);
typedef _FreeC = Void Function(Pointer<Uint8>);
typedef _MallocC = Pointer<Uint8> Function(Size);

/// [code] says what kind of mistake it is, [message] says it in words.
class QuranyException implements Exception {
  QuranyException(this.code, this.message);
  final String code;
  final String message;

  @override
  String toString() => message;
}

/// One loaded engine. Calls may take some milliseconds: in Flutter, make long ones in an isolate.
/// Each isolate opens the library again and shares the same engine.
///
/// With a [folder] bookmarks, notes, plans and settings are kept there, in the files the command
/// line uses, and [fetch] can bring translations, readings and roots. Without one nothing is kept.
class Qurany {
  Qurany(DynamicLibrary library, {this.folder})
      : _call = library.lookupFunction<_CallC, _CallC>('qurany_call'),
        _free = library.lookupFunction<_FreeC, void Function(Pointer<Uint8>)>('qurany_free');

  /// Opens the library at [path], or by its usual name. On iOS it is linked into the app itself.
  factory Qurany.open([String? path, String? folder]) {
    if (path == null && Platform.isIOS) return Qurany(DynamicLibrary.process(), folder: folder);
    final name = Platform.isWindows
        ? 'qurany.dll'
        : Platform.isMacOS
            ? 'libqurany.dylib'
            : 'libqurany.so';
    return Qurany(DynamicLibrary.open(path ?? name), folder: folder);
  }

  final String? folder;
  final _CallC _call;
  final void Function(Pointer<Uint8>) _free;

  // the C runtime is there on every platform, so package:ffi is not needed
  static final DynamicLibrary _c = Platform.isWindows ? DynamicLibrary.open('ucrtbase.dll') : DynamicLibrary.process();
  static final _malloc = _c.lookupFunction<_MallocC, Pointer<Uint8> Function(int)>('malloc');
  static final _release = _c.lookupFunction<_FreeC, void Function(Pointer<Uint8>)>('free');

  Map<String, Object?> _send(Map<String, Object?> request) {
    final bytes = utf8.encode(jsonEncode(request));
    final at = _malloc(bytes.length + 1);
    if (at == nullptr) throw OutOfMemoryError();
    final Pointer<Uint8> out;
    try {
      at.asTypedList(bytes.length + 1)
        ..setAll(0, bytes)
        ..[bytes.length] = 0;
      out = _call(at);
    } finally {
      _release(at);
    }
    if (out == nullptr) throw QuranyException('internal', 'no answer');
    final Map<String, Object?> answer;
    try {
      var length = 0;
      while (out[length] != 0) {
        length++;
      }
      answer = jsonDecode(utf8.decode(Uint8List.fromList(out.asTypedList(length)))) as Map<String, Object?>;
    } finally {
      _free(out);
    }
    return answer;
  }

  Map<String, Object?> _state() {
    final file = File('$folder/state.json');
    return file.existsSync() ? jsonDecode(file.readAsStringSync()) as Map<String, Object?> : {'v': 1};
  }

  void _save(String path, String text) {
    // beside the file first, so that a full disk never leaves half a file
    File(path).parent.createSync(recursive: true);
    (File('$path.new')..writeAsStringSync(text, flush: true)).renameSync(path);
  }

  /// A translation or another file that was fetched earlier.
  bool _load(String id) {
    final file = File('$folder/meals/$id.json');
    return folder != null && file.existsSync() && _send({'add_meal': jsonDecode(file.readAsStringSync())}).containsKey('ok');
  }

  /// The whole answer: `ok`, and beside it what has to be done.
  Map<String, Object?> _ask(Map<String, Object?> request) {
    while (true) {
      final answer = _send({
        ...request,
        if (folder != null) ...{'state': _state(), 'home': folder},
      });
      final error = answer['error'] as Map<String, Object?>?;
      if (error == null) {
        if (folder != null) {
          for (final w in (answer['write'] as List? ?? const [])) {
            final [String path, String text] = (w as List).cast<String>();
            final whole = path.startsWith('~qurany/') ? '$folder/${path.substring(8)}' : path;
            if (text.isNotEmpty) {
              _save(whole, text);
            } else if (File(whole).existsSync()) {
              File(whole).deleteSync();
            }
          }
          if (answer['save'] != null) _save('$folder/state.json', jsonEncode(answer['save']));
        }
        return answer;
      }
      if (error['code'] == 'meal_not_loaded' && _load(error['meal'] as String)) continue;
      throw QuranyException(error['code'] as String, error['message'] as String);
    }
  }

  /// Runs a command that may download: `await q.fetch('tafsir.show', {'ref': '112'})`, `reading.get`,
  /// `meal.get`, `root.get`, `grammar.get`. The engine compares the checksum before anything is kept.
  Future<Map<String, Object?>> fetch(String command, [Map<String, Object?> options = const {}]) async {
    final request = {'run': command, 'with': options};
    var answer = _ask(request);
    final client = HttpClient();
    try {
      // several files may follow each other
      while (answer['fetch'] != null) {
        final url = answer['fetch'] as String;
        final response = await (await client.getUrl(Uri.parse(url))).close();
        if (response.statusCode != 200) throw QuranyException('network', '$url: HTTP ${response.statusCode}');
        answer = _ask({...request, 'fetched': await response.transform(utf8.decoder).join()});
      }
    } on IOException catch (e) {
      throw QuranyException('network', '$e');
    } finally {
      client.close();
    }
    return answer['ok'] as Map<String, Object?>;
  }

  /// Runs a command: `run('search.text', {'query': 'mercy', 'limit': 5})`.
  /// What has to be downloaded first ends in a [QuranyException] with the code `fetch`: use [fetch].
  Map<String, Object?> run(String command, [Map<String, Object?> options = const {}]) {
    final answer = _ask({'run': command, 'with': options});
    if (answer['fetch'] != null) throw QuranyException('fetch', '$command has to download something: use fetch()');
    return answer['ok'] as Map<String, Object?>;
  }

  /// The command line as a function.
  ({int code, String text}) cli(List<String> words, {String lang = 'en', bool color = false}) {
    final a = _ask({'cli': words, 'lang': lang, 'color': color})['ok'] as Map<String, Object?>;
    return (code: a['code'] as int, text: a['text'] as String);
  }

  /// Adds a translation for as long as the program runs: [text] holds 6236 strings in mushaf order,
  /// [notes] the footnotes by ayah index from 0.
  void addMeal({required String id, required String lang, required String name, required List<String> text, Map<int, String> notes = const {}, String source = '', String version = '', String url = ''}) {
    _ask({
      'add_meal': {
        'id': id,
        'lang': lang,
        'name': name,
        'text': text,
        'notes': notes.map((k, v) => MapEntry('$k', v)),
        'source': source,
        'version': version,
        'url': url,
      },
    });
  }
}
