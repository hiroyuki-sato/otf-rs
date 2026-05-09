
* hhea  必須級。横書きメトリクスのヘッダ。numberOfHMetricsがhmtx decodeに必要。
* hmtx  必須級。glyph_idごとのadvanceWidth / leftSideBearing。PDFのWidths相当で必要。
* OS/2  推奨。ascent/descent, weight, bbox系、FontDescriptor用の値に使える。
* name  推奨。フォント名、PostScript名、サブセット名生成の確認に便利。
* post  推奨。ただし最初はformatなど最小でOK。PostScript名やitalic angle系に関係。

* GSUB  文字組版・置換。かな、縦書き、異体字などを本気でやるなら必要。
* GPOS  カーニング・位置調整。PDFに単純配置するだけなら後回し。
* GDEF  GSUB/GPOS補助。単純なglyph抽出には不要。
* BASE  ベースライン情報。最初は不要。
* VORG  CFF系や縦方向向け。今回TTFなら不要寄り。
* vhea  縦書きメトリクス。横書きPDFなら不要。
* vmtx  縦書きメトリクス。横書きPDFなら不要。
* cvt   TrueType hinting用。描画確認・PDF埋め込み最小なら読まなくてよい。
* fpgm  TrueType hinting用。読まなくてよい。
* prep  TrueType hinting用。読まなくてよい。
* gasp  グリッドフィット/スムージング制御。PDF用途では後回し。
