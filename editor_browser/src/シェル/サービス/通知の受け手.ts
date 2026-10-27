import type { 編集ファイルの変更の通知, 起動の印, 変更の通知 } from '../../生成/Webの契約.ts'
import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import type { 保存先の一覧の取得係 } from './保存先の一覧の取得係.ts'
import type { 文書タブの同期係 } from './文書タブの同期係.ts'

// 通知の受け手とは、変更の通知を受けて、文書タブとエクスプローラーを今のエディターに合わせる係のことである。
export class 通知の受け手 {
    constructor(
        private readonly モデル: シェルのモデル,
        private readonly 同期係: 文書タブの同期係,
        private readonly 一覧係: 保存先の一覧の取得係,
    ) {}

    受ける(通知: 変更の通知): void {
        switch (通知.種類) {
            case '接続した':
                void this.接続した(通知.起動の印)
                break
            case '編集ファイルが変わった':
                void this.編集ファイルが変わった(通知)
                break
        }
    }

    // 起動の印が各タブの基準の印と同じなら、全部を取得し直す(取りこぼした通知の送り直しを含む)。
    // 違えば、エディターを起動し直しているため、各タブを保存先で開き直す。
    private async 接続した(今の起動の印: 起動の印): Promise<void> {
        const 一覧の取得 = this.一覧係.取得し直す()
        const タブList = this.モデル.タブ.全部()
        const 古いタブList = タブList.filter((タブ) => タブ.基準().起動の印 !== 今の起動の印)
        if (古いタブList.length === 0) {
            await Promise.all([一覧の取得, this.同期係.全部を取得し直す()])
            return
        }
        const 同期List = タブList.map((タブ) => (古いタブList.includes(タブ) ? this.同期係.開き直す(タブ) : this.同期係.取得し直す(タブ)))
        await Promise.all([一覧の取得, ...同期List])
    }

    // 素データの版より新しい版が通知されたときだけ取得し直す。自分が送った編集の通知は、送った側が取得し直した後に届くことが多く、重ねて取得しない。
    private async 編集ファイルが変わった(通知: 編集ファイルの変更の通知): Promise<void> {
        const タブ = this.モデル.タブ.識別子で探す(通知.基準.識別子)
        if (タブ === undefined || タブ.基準().起動の印 !== 通知.基準.起動の印) return
        const 保存済みだった = タブ.保存済みか()
        if (通知.基準.版 > タブ.素データの版()) {
            await this.同期係.取得し直す(タブ)
        }
        タブ.基準を進める(通知.基準, 通知.保存済みか)
        if (!保存済みだった && タブ.保存済みか()) {
            await this.一覧係.取得し直す()
        }
    }
}
