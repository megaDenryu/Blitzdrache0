import { DivC } from 'sengen-ui'
import { 変更先の鍵 } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 変更先の無くなった下書きの行 } from './変更先の無くなった下書きの行.ts'

// 変更先の無くなった下書きの欄とは、打っている間に、変える手を消したり位置がずれたりして、変更先の対象が無くなった下書きを、文を見せて上端に並べる欄のことである。
// 入力欄が無くなっているため、見せないと、打っていた文が見えないまま残る。送らず、利用者が文を読んで捨てる。
// 下書きの集まりが変わったときだけ行を作り直す(捨てるボタンを押す途中で、行が入れ替わらないようにするため)。
export class 変更先の無くなった下書きの欄 extends DivC {
    private 指紋の今 = ''

    constructor(private readonly 状態: 人物定義のページの状態) {
        super()
    }

    映す(): void {
        const 一覧 = this.状態.変更先の無くなった下書きの一覧()
        const 指紋 = JSON.stringify(一覧.map((下書き) => [変更先の鍵(下書き.変更先), 下書き.文]))
        if (指紋 === this.指紋の今) return
        this.指紋の今 = 指紋
        this.clearChildren().childs(一覧.map((下書き) => new 変更先の無くなった下書きの行(下書き, this.状態)))
    }
}
