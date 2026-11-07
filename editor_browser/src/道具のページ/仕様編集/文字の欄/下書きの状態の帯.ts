import { DivC, SpanC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 下書きの状態, 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 下書きの印, 下書きの状態の帯のクラス, 相手の今の値のクラス } from './style.css.ts'

// 下書きの状態の帯とは、文字の欄の下書きが未送信か食い違ったときだけ、その旨と選べる操作を欄の近くに出す部品のことである。
// 未送信は送り直すか捨てるかを、食い違ったは今の行へ付け替えるか捨てるかを選ぶ。入力中と下書きが無いときは何も出さない。
// 食い違ったときは、相手が書いた今の値も出す(付け替える前に、相手の文を読めるようにするため)。
export class 下書きの状態の帯 extends DivC {
    private 欄: 欄の指定 | undefined
    private 状態の今: 下書きの状態 | undefined
    private 相手の今の値の今: string | undefined
    private readonly 文言 = new SpanC()
    private readonly 相手の今の値 = new SpanC({ class: 相手の今の値のクラス })
    private readonly 送り直すボタン = new 押せるボタン('送り直す')
    private readonly 付け替えるボタン = new 押せるボタン('今の行へ付け替える')
    private readonly 捨てるボタン = new 押せるボタン('捨てる')

    constructor(private readonly 状態: 仕様編集のページの状態) {
        super({ class: 下書きの状態の帯のクラス })
        this.送り直すボタン.onClick(() => this.欄があれば((欄) => 状態.確定する(欄)))
        this.付け替えるボタン.onClick(() => this.欄があれば((欄) => 状態.下書きを今の行へ付け替える(欄)))
        this.捨てるボタン.onClick(() => this.欄があれば((欄) => 状態.下書きを捨てる(欄)))
        this.childs([this.文言, this.相手の今の値, this.送り直すボタン, this.付け替えるボタン, this.捨てるボタン])
    }

    映す(欄: 欄の指定): void {
        this.欄 = 欄
        const 状態 = this.状態.下書き(欄)?.状態
        const 相手の値 = 状態 === '食い違った' ? this.映した値を読む(欄) : undefined
        if (状態 === this.状態の今 && 相手の値 === this.相手の今の値の今) return
        this.状態の今 = 状態
        this.相手の今の値の今 = 相手の値
        this.相手の今の値を映す(相手の値)
        this.印を映す(状態)
        this.送り直すボタン.toggleAttribute('hidden', 状態 !== '未送信', '')
        this.付け替えるボタン.toggleAttribute('hidden', 状態 !== '食い違った', '')
    }

    // 最後に映したファイルの、欄の今の値。欄の行がファイルに無いときは undefined を返す。
    private 映した値を読む(欄: 欄の指定): string | undefined {
        const ファイル = this.状態.映したファイル()
        return ファイル === undefined || 欄.行を読む(ファイル) === undefined ? undefined : 欄.値を読む(ファイル)
    }

    private 相手の今の値を映す(値: string | undefined): void {
        this.相手の今の値.toggleAttribute('hidden', 値 === undefined, '')
        this.相手の今の値.setTextContent(値 === undefined ? '' : `相手の今の値: ${値 === '' ? '(空)' : 値}`)
    }

    private 印を映す(状態: 下書きの状態 | undefined): void {
        switch (状態) {
            case '未送信':
                this.setAttribute(下書きの印.attribute, 下書きの印.value.未送信)
                this.文言.setTextContent('未送信の編集が残っている(送れなかった)')
                return
            case '食い違った':
                this.setAttribute(下書きの印.attribute, 下書きの印.value.食い違った)
                this.文言.setTextContent('送らなかった。相手がこの行を先に変えた')
                return
            default:
                this.toggleAttribute(下書きの印.attribute, false)
                this.文言.setTextContent('')
        }
    }

    private 欄があれば(操作: (欄: 欄の指定) => void): void {
        if (this.欄 !== undefined) 操作(this.欄)
    }
}
