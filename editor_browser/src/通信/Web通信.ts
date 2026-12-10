import type {
    基準,
    基準と保存の状態,
    コマンドの送信の要求,
    取り消しとやり直しの返事,
    道具と保存先の指定,
    編集ファイルの一覧の返事,
    編集ファイルの取得の返事,
    名前を付けて保存する要求,
    外の書き換えの扱いの表記,
    プロジェクトの中身の返事,
    保存する要求,
    閉じる要求,
} from '../生成/Webの契約.ts'
import { プロジェクトの見出し, 経路, type 失敗の本文 } from './経路と失敗の本文.ts'
import { 届かなかった, 成功, 状態の番号から失敗を作る, type 通信の結果 } from './通信の結果.ts'

const 通信の時間の上限 = 30_000

// Web の入口を、生成した型で呼ぶ。fetch は外から受け取り、グローバルの fetch を直に呼ばない。
// 失敗は例外にせず、通信の結果の値として返す。呼ぶ側が失敗の分類(409 と 503 など)で分岐するため。
// このページのプロジェクトを知った後の要求には、すべて見出し `Blitz-Project-Id` を付ける。ポートを持つ別のプロジェクトのエディターが断る(421)ための印であり、送る経路を1つずつ数えずに済むよう、付ける所はここ1か所にしている。
// 識別子の持ち主はシェルである。通信の層はシェルを知らないため、識別子を返す関数を、作るときにコンポジションルートから受け取る。
export class Web通信 {
    constructor(
        private readonly fetch実装: typeof fetch,
        private readonly プロジェクトの識別子を返す: () => string | null,
    ) {}

    プロジェクトの中身を読む(): Promise<通信の結果<プロジェクトの中身の返事>> {
        return this.呼ぶ(経路.プロジェクトの中身, { method: 'GET' })
    }

    開く(指定: 道具と保存先の指定): Promise<通信の結果<基準>> {
        return this.呼ぶ(経路.開く, this.本文つきのPOST(指定))
    }

    新しく作る(指定: 道具と保存先の指定): Promise<通信の結果<基準>> {
        return this.呼ぶ(経路.新しく作る, this.本文つきのPOST(指定))
    }

    編集ファイルを一覧する(): Promise<通信の結果<編集ファイルの一覧の返事>> {
        return this.呼ぶ(経路.編集ファイルの一覧, { method: 'GET' })
    }

    編集ファイルを取得する(識別子: number): Promise<通信の結果<編集ファイルの取得の返事>> {
        return this.呼ぶ(経路.編集ファイル(識別子), { method: 'GET' })
    }

    コマンドを送信する(要求: コマンドの送信の要求): Promise<通信の結果<基準と保存の状態>> {
        return this.呼ぶ(経路.コマンド, this.本文つきのPOST(要求))
    }

    取り消す(今の基準: 基準): Promise<通信の結果<取り消しとやり直しの返事>> {
        return this.呼ぶ(経路.取り消す, this.本文つきのPOST(今の基準))
    }

    やり直す(今の基準: 基準): Promise<通信の結果<取り消しとやり直しの返事>> {
        return this.呼ぶ(経路.やり直す, this.本文つきのPOST(今の基準))
    }

    // 保存先が外で書き換えられていたとき、扱いが「比べて断る」なら書かずに断り(412)、「捨てて書く」なら比べずに書く。
    保存する(今の基準: 基準, 扱い: 外の書き換えの扱いの表記): Promise<通信の結果<基準と保存の状態>> {
        const 要求: 保存する要求 = { ...今の基準, 外の書き換えの扱い: 扱い }
        return this.呼ぶ(経路.保存する, this.本文つきのPOST(要求))
    }

    // 開いている編集ファイルの中身を保存先から読み直す。保存していない変更と取り消しの履歴は捨てる。
    読み直す(今の基準: 基準): Promise<通信の結果<基準と保存の状態>> {
        return this.呼ぶ(経路.読み直す, this.本文つきのPOST(今の基準))
    }

    // 閉じた編集ファイルの基準を返す。
    閉じる(要求: 閉じる要求): Promise<通信の結果<基準>> {
        return this.呼ぶ(経路.閉じる, this.本文つきのPOST(要求))
    }

    名前を付けて保存する(要求: 名前を付けて保存する要求): Promise<通信の結果<基準と保存の状態>> {
        return this.呼ぶ(経路.名前を付けて保存する, this.本文つきのPOST(要求))
    }

    private 本文つきのPOST(本文: 基準 | 道具と保存先の指定 | コマンドの送信の要求 | 保存する要求 | 閉じる要求 | 名前を付けて保存する要求): RequestInit {
        return { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(本文) }
    }

    // 成功の本文は生成した型を信じて読む(Rust の変換が作った値だけが届く)。JSON.parse が返す値の型で受けるため、型の変換は書かない。
    private async 呼ぶ<値>(経路の文: string, 設定: RequestInit): Promise<通信の結果<値>> {
        const 中止 = new AbortController()
        const 予約 = setTimeout(() => 中止.abort(), 通信の時間の上限)
        try {
            const 応答 = await this.fetch実装(経路の文, { ...設定, headers: this.見出しを作る(設定), signal: 中止.signal })
            if (応答.ok) {
                const 本文: 値 = await 応答.json()
                return 成功<値>(本文)
            }
            const 理由 = await this.失敗の理由を読む(応答)
            中止.signal.throwIfAborted()
            return 状態の番号から失敗を作る<値>(応答.status, 理由)
        } catch (エラー) {
            return 届かなかった<値>(エラー instanceof Error ? エラー.message : String(エラー))
        } finally {
            clearTimeout(予約)
        }
    }

    private 見出しを作る(設定: RequestInit): Headers {
        const 見出し = new Headers(設定.headers)
        const 識別子 = this.プロジェクトの識別子を返す()
        if (識別子 !== null) 見出し.set(プロジェクトの見出し, 識別子)
        return 見出し
    }

    private async 失敗の理由を読む(応答: Response): Promise<string> {
        try {
            const 本文: 失敗の本文 = await 応答.json()
            return 本文.理由
        } catch {
            return 応答.statusText
        }
    }
}
