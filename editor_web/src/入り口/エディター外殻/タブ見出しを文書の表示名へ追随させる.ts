import type { 外殻レイアウト } from 'VscodeShellLayout'

// 開いている楽曲の表示名が変わったことを受け取る口。
export interface I文書の表示名の届け先 {
    on表示名の変更(新しい表示名: string): void
}

// 文書の表示名が変わったとき、その文書を開いているタブの見出しを同じ名前へ差し替える。
// 文書を開くたびに1件ずつ作り、受け持つタブの文字列を保持する。
// 保管庫から読み込んだ表示名も同じ知らせを通るため、開いた直後に見出しが保存済みの名前へ揃う。
export class タブ見出しを文書の表示名へ追随させる implements I文書の表示名の届け先 {
    public constructor(
        private readonly _シェル: 外殻レイアウト,
        private readonly _タブの文字列: string,
    ) {}

    public on表示名の変更(新しい表示名: string): void {
        this._シェル.タブのラベルを変える(this._タブの文字列, 新しい表示名)
    }
}
