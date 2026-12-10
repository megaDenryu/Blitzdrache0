import { SelectC } from 'sengen-ui'
import { 章の選択欄のクラス } from './style.css.ts'

// 章の選択欄とは、場面の条件の始まりの章か終わりの章を、進行の定義の章の名前から選ぶ選択欄のことである。先頭の選択肢は、章を省く(null)ことを表す。
// 場面に書かれた名前が進行の定義に無いときは、その名前を、定義に無いと分かる文で選択肢に足す(誤りを見せ、選び直せるようにするため)。
// 名前と選んでいる値が変わったときだけ選択肢を作り直す(開いている選択肢を、映し直しで壊さないため)。
export class 章の選択欄 extends SelectC {
    private 選択肢の指紋 = ''

    constructor(選んだ: (章: string | null) => void) {
        super({ class: 章の選択欄のクラス })
        this.onSelectChange(() => 選んだ(this.getValue() === '' ? null : this.getValue()))
    }

    // 使えるかが偽のとき(送信中)は選べない。前の条件の変更の結果が映る前に選ぶと、古い条件から新しい条件を作って上書きするためである。
    映す(進行の定義の章の名前list: readonly string[], 今の章: string | null, 省くときの文: string, 使えるか: boolean): void {
        this.setDisabled(!使えるか)
        const 定義に無い名前 = 今の章 !== null && !進行の定義の章の名前list.includes(今の章) ? 今の章 : undefined
        const 指紋 = JSON.stringify([進行の定義の章の名前list, 定義に無い名前, 省くときの文])
        if (指紋 !== this.選択肢の指紋) {
            this.選択肢の指紋 = 指紋
            const 定義にある選択肢List = 進行の定義の章の名前list.map((名前) => ({ value: 名前, text: 名前 }))
            const 定義に無い選択肢List = 定義に無い名前 === undefined ? [] : [{ value: 定義に無い名前, text: `「${定義に無い名前}」(進行の定義に無い)` }]
            this.setOptions([{ value: '', text: 省くときの文 }, ...定義にある選択肢List, ...定義に無い選択肢List])
        }
        const 値 = 今の章 ?? ''
        if (this.getValue() !== 値) this.setValue(値)
    }
}
