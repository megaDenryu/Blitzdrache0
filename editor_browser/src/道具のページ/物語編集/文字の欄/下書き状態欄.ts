import { DivC, SpanC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 下書きの状態, 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 下書きの状態の属性, 下書き状態欄のクラス, 相手の今の値のクラス } from './style.css.ts'

// 下書き状態欄とは、文字の欄の下書きが未送信か食い違ったときだけ、その旨と選べる操作を欄の近くに出す部品のことである。
// 未送信は送り直すか捨てるかを、食い違ったは今の値へ付け替えるか捨てるかを選ぶ。入力中と下書きが無いときは何も出さない。
// 食い違ったときは、相手が書いた今の値も出す(付け替える前に、相手の文を読めるようにするため)。
export class 下書き状態欄 extends DivC {
    private 変更先: 文字の欄の変更先 | undefined
    private 状態の今: 下書きの状態 | undefined
    private 相手の今の値の今: string | undefined
    private readonly 文言 = new SpanC()
    private readonly 相手の今の値 = new SpanC({ class: 相手の今の値のクラス })
    private readonly 送り直すボタン = new 押せるボタン('送り直す')
    private readonly 付け替えるボタン = new 押せるボタン('今の値へ付け替える')
    private readonly 捨てるボタン = new 押せるボタン('捨てる')

    constructor(private readonly 状態: 物語編集のページの状態) {
        super({ class: 下書き状態欄のクラス })
        this.送り直すボタン.onClick(() => this.変更先があれば((変更先) => 状態.確定する(変更先)))
        this.付け替えるボタン.onClick(() => this.変更先があれば((変更先) => 状態.下書きを今の値へ付け替える(変更先)))
        this.捨てるボタン.onClick(() => this.変更先があれば((変更先) => 状態.下書きを捨てる(変更先)))
        this.childs([this.文言, this.相手の今の値, this.送り直すボタン, this.付け替えるボタン, this.捨てるボタン])
    }

    映す(変更先: 文字の欄の変更先): void {
        this.変更先 = 変更先
        const 状態 = this.状態.下書き(変更先)?.状態
        const 相手の値 = 状態 === '食い違った' ? this.状態.映した値(変更先) : undefined
        if (状態 === this.状態の今 && 相手の値 === this.相手の今の値の今) return
        this.状態の今 = 状態
        this.相手の今の値の今 = 相手の値
        this.相手の今の値を映す(相手の値)
        this.状態を映す(状態)
        this.送り直すボタン.toggleAttribute('hidden', 状態 !== '未送信' && 状態 !== '分割を送れなかった', '')
        this.付け替えるボタン.toggleAttribute('hidden', 状態 !== '食い違った', '')
    }

    private 相手の今の値を映す(値: string | undefined): void {
        this.相手の今の値.toggleAttribute('hidden', 値 === undefined, '')
        this.相手の今の値.setTextContent(値 === undefined ? '' : `相手の今の値: ${値}`)
    }

    private 状態を映す(状態: 下書きの状態 | undefined): void {
        switch (状態) {
            case '未送信':
                this.setAttribute(下書きの状態の属性.attribute, 下書きの状態の属性.value.未送信)
                this.文言.setTextContent('未送信の編集が残っている(送れなかった)')
                return
            case '分割を送れなかった':
                this.setAttribute(下書きの状態の属性.attribute, 下書きの状態の属性.value.未送信)
                this.文言.setTextContent('Enter の分割を送らなかった(前の送信が返る前に打ち続けた)。送り直すと文だけが送られる。分割するなら、もう一度 Enter を押す')
                return
            case '食い違った':
                this.setAttribute(下書きの状態の属性.attribute, 下書きの状態の属性.value.食い違った)
                this.文言.setTextContent('送らなかった。相手がこの欄を先に変えた')
                return
            default:
                this.toggleAttribute(下書きの状態の属性.attribute, false)
                this.文言.setTextContent('')
        }
    }

    private 変更先があれば(操作: (変更先: 文字の欄の変更先) => void): void {
        if (this.変更先 !== undefined) 操作(this.変更先)
    }
}
