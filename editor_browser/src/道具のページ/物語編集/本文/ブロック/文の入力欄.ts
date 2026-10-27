import { TextAreaC } from 'sengen-ui'
import { スカラー値の数を入力欄の位置へ換算する, type 文字の欄の宛先 } from '../../操作/index.ts'
import type { 物語編集のページの状態 } from '../../ページの状態/index.ts'
import type { 本文の操作係 } from '../本文の操作係.ts'
import { キー操作を判定する } from './文入力のキー操作.ts'
import { 文の入力欄のクラス } from './style.css.ts'

// 文の入力欄とは、地の文と台詞のブロック1つの複数行の入力欄のことである。打つたびに下書きを置き、確定(blur)で送る。
// 入力欄に出す文は、下書きがあれば下書きの文、無ければ最後に映した物語帳の値である。入力中の欄へ同じ文を書き戻すとキャレットが飛ぶため、違うときだけ書く。
// Enter(修飾キーなし)で入力位置の所で分割し、先頭で範囲を選んでいないときの Backspace で前と結合する。変換中のキーは素通しする。
export class 文の入力欄 extends TextAreaC {
    private readonly 宛先: 文字の欄の宛先

    constructor(
        private readonly ブロック: string,
        private readonly 状態: 物語編集のページの状態,
        private readonly 操作: 本文の操作係,
    ) {
        super({ class: 文の入力欄のクラス, rows: 1, placeholder: '本文を書く', spellcheck: false })
        this.宛先 = { 種類: 'ブロックの文', ブロック }
        this.onFocus(() => 操作.触れた(ブロック))
        this.onInput(() => this.打った())
        this.onChange(() => 状態.確定する(this.宛先))
        this.onKeyDown((キー) => this.キーを押した(キー))
    }

    映す(): void {
        const 文 = this.状態.下書き(this.宛先)?.文 ?? this.状態.映した値(this.宛先) ?? ''
        if (this.getValue() === 文) return
        this.setValue(文)
        this.autoFitToContent()
    }

    // 位置は文の先頭からのスカラー値の数である。入力欄の位置へ換算してキャレットを置き、フォーカスを移す。
    入力位置を置く(位置: number): void {
        const 入力欄の位置 = スカラー値の数を入力欄の位置へ換算する(this.getValue(), 位置)
        this.focus().setSelectionRange(入力欄の位置, 入力欄の位置)
    }

    private 打った(): void {
        this.autoFitToContent()
        this.状態.下書きを置く(this.宛先, this.getValue())
    }

    private キーを押した(キー: KeyboardEvent): void {
        switch (キー操作を判定する(キー, this.getSelectionStart(), this.getSelectionEnd())) {
            case '分割する':
                キー.preventDefault()
                this.操作.分割する(this.ブロック, this.getValue(), this.getSelectionStart())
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
