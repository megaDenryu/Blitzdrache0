import { スカラー値の数を入力欄の位置へ換算する } from '../../操作/index.ts'
import type { 物語編集のページの状態 } from '../../ページの状態/index.ts'
import { 複数行の入力欄 } from '../../文字の欄/複数行の入力欄.ts'
import type { 本文の操作係 } from '../本文の操作係.ts'
import { キー操作を判定する } from './文入力のキー操作.ts'

// 文の入力欄とは、地の文と台詞のブロック1つの複数行の入力欄のことである。打つたびに下書きを置き、確定(blur)で送る(下書きの扱いは複数行の入力欄が持つ)。
// Enter(修飾キーなし)で入力位置の所で分割し、先頭で範囲を選んでいないときの Backspace で前と結合する。変換中のキーは素通しする。
// 分割は、ブロックのツールバーの「ここで分ける」からも呼ぶ。日本語入力によっては Enter と Backspace が変換中のキーとして届き、キーでは分割と結合ができないためである。
export class 文の入力欄 extends 複数行の入力欄 {
    constructor(
        private readonly ブロック: string,
        状態: 物語編集のページの状態,
        private readonly 操作: 本文の操作係,
    ) {
        super(状態, '本文を書く')
        this.欄.onFocus(() => 操作.触れた(ブロック))
        this.欄.onKeyDown((キー) => this.キーを押した(キー))
    }

    // 位置は文の先頭からのスカラー値の数である。入力欄の位置へ換算してキャレットを置き、フォーカスを移す。
    入力位置を置く(位置: number): void {
        const 入力欄の位置 = スカラー値の数を入力欄の位置へ換算する(this.文を読む(), 位置)
        this.欄.focus().setSelectionRange(入力欄の位置, 入力欄の位置)
    }

    // 入力欄が最後に持っていた入力位置で分割する。入力欄のフォーカスが外れていても、ブラウザは入力位置を覚えている。
    入力位置で分ける(): void {
        this.操作.分割する(this.ブロック, this.文を読む(), this.欄.getSelectionStart())
    }

    private キーを押した(キー: KeyboardEvent): void {
        switch (キー操作を判定する(キー, this.欄.getSelectionStart(), this.欄.getSelectionEnd())) {
            case '分割する':
                キー.preventDefault()
                this.入力位置で分ける()
                return
            case '前と結合する':
                キー.preventDefault()
                this.操作.前と結合する(this.ブロック)
                return
            case '素通しする':
                return
        }
    }
}
