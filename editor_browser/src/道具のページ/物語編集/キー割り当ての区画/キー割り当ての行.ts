import { DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { キー表示のクラス, 割り当ての行のクラス, 操作名のクラス } from './style.css.ts'

const キー入力待ち中の表示 = 'キーを押す(Esc で取り消し)'

// キー割り当ての行とは、ショートカットの操作1つの名前と、割り当て中のキー組み合わせと、変更ボタンを並べた部品のことである。
// 変更ボタンを押すと、キー入力待ちを始める。キー入力待ちの切り替えでは、行を作り直さず、キー組み合わせの文だけを替える(押した変更ボタンを DOM から消さないため)。
export class キー割り当ての行 extends DivC {
    private readonly キー表示 = span({ class: キー表示のクラス })
    private 表示の今 = ''

    constructor(操作名: string, キー入力待ちを始める: () => void) {
        super({ class: 割り当ての行のクラス })
        this.childs([span({ class: 操作名のクラス, text: 操作名 }), this.キー表示, new 押せるボタン('変更').onClick(キー入力待ちを始める)])
    }

    映す(キー組み合わせの文: string, キー入力待ち中か: boolean): void {
        const 文 = キー入力待ち中か ? キー入力待ち中の表示 : キー組み合わせの文
        if (文 === this.表示の今) return
        this.表示の今 = 文
        this.キー表示.setTextContent(文)
    }
}
