import { DivC, span } from 'sengen-ui'
import { 変更先の鍵 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 変更先の無くなった下書きの行 } from './変更先の無くなった下書きの行.ts'
import { 変更先の無くなった下書きの通知欄のクラス } from './style.css.ts'

// 変更先の無くなった下書きの通知欄とは、打っている間に相手がブロック・章・登場人物を消したため、入力欄が無くなった下書きを、文を見せて並べる欄のことである。
// 利用者は、文を読んで、捨てる。下書きが無い間は、何も表示しない。並びが変わったときだけ組み直す(捨てるボタンを押している間に、映し直しで壊さないため)。
export class 変更先の無くなった下書きの通知欄 extends DivC {
    private 指紋の今 = ''

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 変更先の無くなった下書きの通知欄のクラス })
    }

    映す(): void {
        const 下書きList = this.状態.変更先の無くなった下書きの一覧()
        const 指紋 = JSON.stringify(下書きList.map((下書き) => [変更先の鍵(下書き.変更先), 下書き.文]))
        if (指紋 === this.指紋の今) return
        this.指紋の今 = 指紋
        this.clearChildren()
        if (下書きList.length === 0) return
        this.child(span({ text: '相手が消した所へ書いていた文が残っている。読んで、捨てる' }))
        this.childs(下書きList.map((下書き) => new 変更先の無くなった下書きの行(下書き, this.状態)))
    }
}
