# RBootStrap — Codex / ChatGPT

## Working in RBootStrap

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

Render a button with its original classes. Check its appearance before enabling interaction and its keyboard behavior afterwards.

Keep component markup independent of the host runtime.

元のクラスを付けたボタンを描画し、対話処理の開始前に外観、開始後にキーボード操作を確認します。

部品のマークアップをホストの実行環境から独立させます。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Keep existing translations aligned. Ask before adding README.japan.md.

## RBootStrap — proposal review / 設計案の確認

Check keyboard navigation, Escape and focus restoration with the enhanced control enabled.

拡張した部品でキーボード移動、Escape、フォーカス復帰を確認します。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm)
