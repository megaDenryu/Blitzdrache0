import { TextInputC } from 'sengen-ui'
import { 入力欄のクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 一行の入力欄のクラス } from './style.css.ts'

// 一行の入力欄とは、文字の欄1つの1行の入力欄のことである。名前・劇薬の種・名前の控えなど、改行を含められない欄に使う。
// 打つたびに下書きを置き、確定(change と blur。1行の欄は Enter で change が起き、IME の変換中の Enter では起きない)で送る。
// 変更先は映すたびに受け取る。同じ入力欄が別の対象の欄になることがあるためである。
// 入力欄に出す文は、下書きがあれば下書きの文、無ければ最後に映した素データの値である。入力中の欄へ同じ文を書き戻すとキャレットが飛ぶため、違うときだけ書く。
export class 一行の入力欄 extends TextInputC {
    private 変更先: 文字の欄の変更先 | undefined
    private 入力位置を持つか = false

    constructor(
        private readonly 状態: 人物定義のページの状態,
        補助の文: string,
    ) {
        super({ class: [入力欄のクラス, 一行の入力欄のクラス], placeholder: 補助の文 })
        this.onInput(() => this.打った())
        this.onChange(() => this.確定した())
        this.onFocus(() => {
            this.入力位置を持つか = true
        })
        this.onBlur(() => {
            this.入力位置を持つか = false
            this.確定した()
        })
    }

    // 入力位置を置く。置けたか(入力欄が入力位置を受け取ったか)を返す。画面に出ていない欄には置けない。
    入力位置を置く(): boolean {
        this.focus()
        return this.入力位置を持つか
    }

    映す(変更先: 文字の欄の変更先): void {
        this.変更先 = 変更先
        const 文 = this.状態.欄の文(変更先)
        if (this.getValue() !== 文) this.setValue(文)
    }

    private 打った(): void {
        if (this.変更先 !== undefined) this.状態.下書きを置く(this.変更先, this.getValue())
    }

    private 確定した(): void {
        if (this.変更先 !== undefined) this.状態.欄が確定の出来事を受けた(this.変更先)
    }
}
