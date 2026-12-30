// dart run test/check.dart path/to/libqurany.so
import 'dart:io';

import 'package:qurany/qurany.dart';

void expect(Object? a, Object? b) {
  if ('$a' != '$b') throw StateError('$a is not $b');
}

void main(List<String> args) async {
  final q = Qurany.open(args.isEmpty ? null : args.first);
  expect(q.run('ref.id', {'ref': '2:255'})['id'], 262);
  final hit = (q.run('search', {'query': 'NİYET', 'meal': 'tr-ozek'})['ayahs'] as List).first as Map;
  expect(hit['ref'], '2:197');
  expect(q.cli(['yasin', '1'], lang: 'tr').text.split('\n').first, 'Yâsîn 36:1');
  try {
    q.run('ayah.show', {'ref': 'bakra 5'});
    throw StateError('no error');
  } on QuranyException catch (e) {
    expect(e.code, 'ref');
  }
  q.addMeal(id: 'x-mine', lang: 'x', name: 'Mine', text: List.generate(6236, (i) => 'metin $i'), notes: {0: 'not'});
  final ayah = (q.run('ayah.show', {'ref': '1:1', 'meal': 'x-mine', 'notes': true})['ayahs'] as List).first as Map;
  expect((ayah['meals'] as List).first, {'id': 'x-mine', 'name': 'Mine', 'text': 'metin 0', 'notes': 'not'});
  try {
    q.run('bookmark.add', {'ref': '2:255'});
    throw StateError('kept without a folder');
  } on QuranyException catch (e) {
    expect(e.code, 'state');
  }

  // with a folder records stay, also for the next one who opens it
  final folder = Directory.systemTemp.createTempSync('qurany').path;
  Qurany.open(args.isEmpty ? null : args.first, folder).run('bookmark.add', {'ref': '2:255', 'label': 'taht'});
  final kept = Qurany.open(args.isEmpty ? null : args.first, folder);
  expect(((kept.run('bookmark.list').values.whereType<List>().first).first as Map)['ref'], '2:255');
  if (args.contains('--fetch')) {
    await kept.fetch('reading.get', {'id': 'warsh'});
    expect(((kept.run('reading.show', {'ref': '1:4', 'reading': 'warsh'})['ayahs'] as List).first as Map)['ref'], '1:3');
    expect(File('$folder/meals/reading.warsh.json').existsSync(), true);
    try {
      kept.run('tafsir.show', {'ref': '112'});
      throw StateError('downloaded nothing and said nothing');
    } on QuranyException catch (e) {
      expect(e.code, 'fetch');
    }
    // two files in one question
    final both = await kept.fetch('tafsir.lengths', {'ref': '112', 'tafsir': 'jalalayn,ibn-kathir'});
    expect((both['rows'] as List).length, 5);
    expect(((kept.run('tafsir.own')['rows'] as List).length), 2);
  }
  Directory(folder).deleteSync(recursive: true);

  for (var i = 0; i < 2000; i++) {
    q.run('surah.info', {'ref': '${i % 114 + 1}'});
  }
  print('dart ok');
}
