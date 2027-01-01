# 使用說明

[← 回到首頁](../README.md) · [English](en/usage.md)

## Windows

1. 下載 `aletsch-windows-x64.zip`，解壓縮。
2. 在電腦版 LINE 打開要備份的聊天。LINE 的視窗要開著，被其他視窗擋住沒關係。
3. 雙擊 `aletsch.exe`，按「開始備份」。
4. 備份檔會存到「文件」裡的 `aletsch` 資料夾。

如果 Windows 跳出「已保護您的電腦」，按「其他資訊」，再按「仍要執行」。

## Mac

1. 下載 `aletsch-macos-arm64.tar.gz`，解壓縮。
2. 打開 `Aletsch.app`。程式沒有 Apple 的開發者簽章，第一次會被系統擋下。請到「系統設定 → 隱私權與安全性」，往下捲，按「強制打開」。
3. 到「系統設定 → 隱私權與安全性」，允許 Aletsch 使用「輔助使用」和「螢幕與系統錄音」。
4. 在 LINE 打開要備份的聊天，再回到 aletsch 按「開始備份」。
5. 備份檔會存到「文件」裡的 `aletsch` 資料夾。

**背景（預設）**：LINE 可以被其他視窗蓋住，或留在另一個桌面，備份時電腦可以照常使用。請不要關閉 LINE 的視窗；縮小或隱藏的話，它會自己回來。途中在 LINE 切換聊天會讓備份停下，已經讀到的內容會存下來。

背景備份不會用截圖核對文字，也不能保留聊天畫面。目前只在一台 Mac 上測試過。

**前景**：LINE 會移到最前面，備份時請不要操作 LINE。需要保留聊天畫面時請選這個。

兩種方式備份時，螢幕都不能鎖定。

如果還是打不開，可以在[終端機](#在終端機使用)執行下面這行，再試一次。請確定檔案是從[官方下載頁](https://github.com/frakw/aletsch/releases/latest)取得的。

```
xattr -dr com.apple.quarantine Aletsch.app aletsch
```

## Android 手機（接電腦）

手機不需要 root，也不用安裝 App。

**準備電腦**

1. 下載 Windows 或 Mac 版的 aletsch，解壓縮。
2. 下載 [Android 的 platform-tools](https://developer.android.com/tools/releases/platform-tools)，解壓縮。
3. 把 `aletsch.exe`（Mac 是 `Aletsch.app`）放進 `platform-tools` 資料夾。

**準備手機**

1. 打開「開發人員選項」。多數手機是到「設定 → 關於手機」，連點「版本號碼」七次。不同廠牌的位置可能不一樣。
2. 在「開發人員選項」打開「USB 偵錯」。
3. 用 USB 線接上電腦，手機詢問時按「允許」。

**開始備份**

1. 在手機的 LINE 打開要備份的聊天，讓螢幕保持亮著。
2. 在電腦打開 aletsch，選「Android 手機」。
3. 選「前景」或「背景」，按「開始備份」。

備份檔會存到「文件」裡的 `aletsch` 資料夾。

### 前景和背景

| | 前景 | 背景（實驗性） |
|---|---|---|
| 手機畫面 | 看得到 LINE 捲動 | LINE 在看不見的螢幕上執行 |
| 備份時使用手機 | 請不要使用 | 可以用其他 App |
| 需要的版本 | 不限 | Android 11 以上 |

背景備份時，如果在手機上打開 LINE，它會回到手機畫面，備份也會停下。已經讀到的內容會存下來，備份檔會寫明讀到哪一天。

背景備份目前只在一支 Android 17 手機上測試過。較舊的 Android 可能會影響你打字；如果手機不支援，請改用前景。

如果電腦找不到手機，執行 `adb devices`（Mac 是 `./adb devices`）。看到 `unauthorized` 代表手機上還沒按「允許」。

備份完可以關掉 USB 偵錯。

## iPad（接 Mac）

這是實驗性功能，需要 Mac、[Xcode](https://apps.apple.com/app/xcode/id497799835) 和一個 Apple 帳號，免費帳號就可以。

iPad 上的 App 不能讀取別的 App，所以 aletsch 會用 Xcode 在 iPad 上安裝一個小的測試程式。它只讀取畫面和上下拖曳，不會點選或打字。

**第一次設定**

1. 在 Mac 安裝 Xcode，打開「設定 → 帳號」，加入你的 Apple 帳號。
2. 用線接上 iPad，在 iPad 上按「信任」。
3. 在 iPad 打開「設定 → 隱私權與安全性 → 開發者模式」，照指示重新開機。找不到的話，先打開一次 Xcode 並接著 iPad。
4. 在 iPad 的 LINE 打開要備份的聊天。
5. 在 Mac 打開 aletsch，選「iPad」，打開「第一次設定，或簽章過期」，按「開始備份」。這會用你的 Apple 帳號建立憑證，並註冊這台 iPad。
6. 如果 iPad 說開發者不受信任，到「設定 → 一般 → VPN 與裝置管理」，點你的帳號並按「信任」，再開始一次。

**之後每次備份**

1. 在 iPad 的 LINE 打開聊天，捲到最新訊息。
2. 直拿 iPad，解鎖並接著線。
3. 在 aletsch 選「iPad」，按「開始備份」。

備份時請不要操作 iPad。它比其他裝置慢，長聊天可以用 `--since` 只讀最近的訊息。

用免費帳號時，簽章 7 天後會過期。到時再打開一次「第一次設定，或簽章過期」即可。

不再使用時，在 iPad 刪除名為 Look 的 App，並關掉開發者模式。

## 在終端機使用

只用視窗版的話，可以跳過這一節。

- **Windows**：打開 aletsch 所在的資料夾，在上方的網址列輸入 `cmd`，按 Enter。
- **Mac**：打開「終端機」，輸入 `cd` 和一個空格，把資料夾拖進視窗，按 Enter。執行時指令前面要加 `./`，例如 `./aletsch`。

這樣執行時，備份檔會存到目前的資料夾，不是「文件」裡的 `aletsch` 資料夾。

| 指令 | 用途 |
|---|---|
| `aletsch` | 備份這台電腦上 LINE 開著的聊天 |
| `aletsch --android` | 備份手機上 LINE 開著的聊天 |
| `aletsch --ipad` | 備份接著 Mac 的 iPad 上 LINE 開著的聊天 |
| `aletsch --ipad --ipad-setup` | 第一次使用 iPad，或簽章過期時 |
| `aletsch --in-foreground` | Mac：把 LINE 移到最前面備份，並用截圖核對 |
| `aletsch --android --in-background` | 背景備份，手機可以用其他 App |
| `aletsch -o 資料夾` | 存到指定的資料夾 |
| `aletsch --since 2026-01-01` | 只備份這一天以後的訊息 |
| `aletsch --minutes 10` | 最多讀十分鐘 |
| `aletsch --me 小安` | 設定備份檔裡你自己的名字，預設是「我」 |
| `aletsch --ocr off` | 不截圖核對，速度較快 |
| `aletsch --keep-screens` | 一併保留聊天畫面 |
| `aletsch --watch` | 備份時看得到 LINE 的畫面 |
| `aletsch --no-panel` | 不蓋住 LINE，也不顯示進度 |
| `aletsch gui` | 打開視窗 |

按 Ctrl-C 可以中途停止，已經讀到的內容會存下來。`aletsch --help` 會列出所有選項。

## 備份時的遮罩

用電腦版 LINE 備份時，aletsch 會蓋住 LINE 的視窗，避免不小心點到。上面會顯示讀了幾則訊息、讀到哪一天和經過時間。

- **停止**：結束備份，已經讀到的內容會存下來。
- **隱藏遮罩**：縮成右上角的一小條，讓你看到讀取過程。備份會繼續進行，這時請不要操作 LINE。
- **顯示遮罩**：重新蓋住 LINE。

想一開始就看到 LINE，可以在視窗關掉「讀取時顯示遮罩」，或加上 `--watch`。

## 很長的聊天

LINE 會把捲過的訊息都留在記憶體裡，累積太多就會當掉。所以在 Android 上，aletsch 會在記憶體快滿之前停下來存檔，並在備份檔裡寫明讀到哪一天。

- **接電腦備份**：目前不能從停下的地方接著讀。
- **Android App**：可以[分段備份](android-app.md#很長的聊天)，並自動接成一份。

## 保留聊天畫面

加上 `--keep-screens`，或在視窗勾選「同時保留聊天畫面」，就會把讀過的畫面存成圖片。另外還會產生一個網頁，點一則訊息就能看到當時的畫面。

- 圖片沒有加密，打開就看得到聊天內容，請妥善保管。
- 手機的聊天每一百則大約占 6 到 7 MB，照片多時會更大。
- 備份會變慢。
- 不要的話，刪掉名稱結尾是 `screens` 的資料夾和同名的 `.html` 檔即可，文字備份不受影響。

## 怎麼知道備份完不完整

打開 TXT 看標題下面那一行：

- 寫著「不完整」：沒有讀到聊天開頭，或中間有地方接不上。後面會寫明原因。
- 寫著「可能不完整」：從電腦版或 iPad 的 LINE 讀取時都會出現。它們可能少了只存在手機上的訊息，程式無法得知。

JSON 裡有更詳細的資訊，見[備份檔格式](../examples/README.md)。
