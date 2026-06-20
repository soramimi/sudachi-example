
# Sudachi C++ API Test

Sudachi（日本語形態素解析器）の Rust 実装である `sudachi.rs` を、C++ から利用するための検証プロジェクトです。

## 構成

```text
.
├── cpp/                 C++ サンプル
├── sudachi-capi/        sudachi.rs を C ABI で公開する薄い wrapper
├── sudachi-dictionary/  Sudachi 辞書への symlink
├── sudachi-dictionary-20260428/
└── sudachi.rs/          GitHub から clone した sudachi.rs
```

`sudachi.rs` は upstream clone として扱い、このプロジェクト固有の C API 実装は `sudachi-capi/` に分離しています。

## ビルド

Rust 側の C API wrapper と C++ サンプルをビルドします。

```sh
make cpp
```

`sudachi-capi` はローカルの `sudachi.rs/sudachi` に path dependency しています。通常のビルドではネットワークアクセスを避けるため `cargo build --offline` を使います。

## 実行

C++ サンプルは標準入力から UTF-8 テキストを読み取り、形態素解析結果を表示します。

```sh
echo 吾輩は猫である | ./cpp/myapp
```

または、ビルド込みで以下を実行できます。

```sh
make run-cpp
```

出力列は以下です。

```text
表層形	読み	品詞
```

例:

```text
吾輩	ワガハイ	代名詞,*,*,*,*,*
は	ハ	助詞,係助詞,*,*,*,*
猫	ネコ	名詞,普通名詞,一般,*,*,*
で	デ	助動詞,*,*,*,助動詞-ダ,連用形-一般
ある	アル	動詞,非自立可能,*,*,五段-ラ行,終止形-一般
EOS
```

## 辞書

現在のサンプルは以下の辞書を使います。

```text
sudachi-dictionary/system_small.dic
```

辞書を取得する場合は以下を実行します。

```sh
make download-dic-small
```

## 既存 CLI の確認

`sudachi.rs` 側の CLI を直接使う場合は以下です。

```sh
make run
```
