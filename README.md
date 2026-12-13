# 欧路词典命令行工具

本仓库提供欧路词典 `eudic` 命令行工具和 Codex 插件。你可以用它查看或管理欧路词典中的生词本、单词和笔记。

- 命令名为 `eudic`。
- 仓库名为 `eudic-cli`。
- 发布包同时提供独立命令行工具和 Codex 插件。
- Codex 插件包含 `eudic` 技能和预置的 `eudic` 可执行文件。

## 系统要求

- 使用 Apple 芯片的 Mac
- macOS
- 欧路词典账户
- 安装 Codex 插件时需要 Codex
- 可以访问 GitHub 和欧路词典的网络

当前发布包提供适用于 Apple 芯片 Mac 的可执行文件。

## 安装

### 让 Codex 安装

打开本地 Codex 会话，然后发送下面的消息。

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 安装欧路词典命令行工具。运行 `eudic help`，然后打开私密输入框，让我保存欧路词典授权码。

这条消息只提供 GitHub 网址。Codex 会按照网址中的安装文档完成安装。你不需要克隆仓库，也不需要安装 Rust。

安装完成后，运行下面的命令检查工具。

```sh
eudic --version
```

### 使用安装脚本

如果你使用终端，可以运行下面的命令。

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer"
```

安装脚本执行以下操作。

1. 下载最新的 GitHub 发布包。
2. 使用 `SHA256SUMS` 校验发布包。
3. 将插件和预置的 `eudic` 可执行文件安装到 `~/.local/share/eudic/marketplace`。
4. 在 Codex 中注册 `eudic-releases` 市场，并安装 `eudic@eudic-releases`。
5. 将命令安装到 `~/.local/bin/eudic`。
6. 如有必要，将 `~/.local/bin` 加入新的 `zsh` 会话。

安装后打开新的终端窗口，然后检查安装结果。

```sh
eudic --version
eudic help
```

检查 Codex 插件。

```sh
codex plugin list --marketplace eudic-releases
```

列表应显示已安装的 `eudic` 插件。

### 只安装命令行工具

如果你不需要 Codex 插件，可以只安装独立命令行工具。

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer" --cli-only
```

### 直接下载发布包

你可以直接打开 [最新发布页](https://github.com/gameofby/eudic-cli/releases/latest)，下载 [Apple 芯片归档包](https://github.com/gameofby/eudic-cli/releases/latest/download/eudic-macos-arm64.tar.gz)，并使用发布页中的 `SHA256SUMS` 校验文件。

归档包包含 Codex 市场、插件、技能和 `eudic` 可执行文件。手工安装时，请将可执行文件移到 `PATH` 中的目录，然后设置可执行权限并验证安装。

```sh
mkdir -p "$HOME/.local/bin"
mv plugins/eudic/bin/eudic "$HOME/.local/bin/eudic"
chmod 755 "$HOME/.local/bin/eudic"
"$HOME/.local/bin/eudic" --version
```

完整的安装说明见 [INSTALL.md](INSTALL.md)。

## 获取欧路词典授权码

1. 打开[欧路词典 Open API 授权页面](https://my.eudic.net/OpenAPI/Authorization)。
2. 登录包含你的欧路词典数据的账户。
3. 选择 **获取授权** 或页面上的授权按钮。
4. 复制页面显示的完整授权码。

授权码可能以 `NIS ` 开头。请复制完整内容。

请勿将授权码发送到聊天、截图、问题单或终端命令中。

授权页面和更多说明见[欧路词典 Open API 文档](https://my.eudic.net/OpenAPI/Doc_Index)。

## 将授权码保存到 macOS 钥匙串

运行下面的命令。

```sh
eudic auth login
```

命令会打开一个 macOS 私密输入框。输入框会隐藏你粘贴的内容。

1. 将授权码粘贴到输入框。
2. 选择 **Save**。
3. 确认命令输出 `Saved the Eudic token in macOS Keychain.`。

`eudic login` 是兼容旧版本的快捷键。新脚本和新文档应使用 `eudic auth login`。

命令行工具使用 macOS 钥匙串保存授权码。钥匙串字段如下。

| 字段 | 值 |
| --- | --- |
| 服务 | `eudic-cli` |
| 账户 | `api.frdic.com` |

命令使用系统提供的固定路径 `/usr/bin/security` 访问钥匙串。系统会统一管理这项访问权限。`eudic` 可执行文件更新后，钥匙串的访问身份不会随二进制文件路径变化。

macOS 第一次询问是否允许访问钥匙串时，请确认请求者是 `/usr/bin/security`，然后选择 **始终允许**。完成授权后，后续命令可以直接读取钥匙串，不需要每次重新输入授权码。

命令行工具不会将授权码写入终端、配置文件、命令参数或仓库。它也不会在输出中显示授权码。

### 检查授权状态

运行下面的命令。

```sh
eudic auth status
```

欧路词典接受授权码时，命令输出：

```json
{"authenticated": true}
```

常见 HTTP 错误的含义如下。

| HTTP 状态 | 含义 |
| --- | --- |
| `401` | 授权码无效或已过期 |
| `403` | 授权码没有所需的账户权限 |
| `429` | 请求超过速率限制，请稍后重试 |

如需替换授权码，请再次运行 `eudic auth login`。命令会替换现有的钥匙串项目。

## 在 Codex 中使用

安装脚本会注册 `eudic-releases` 市场，并安装 `eudic@eudic-releases` 插件。插件包含 `eudic` 技能和预置的 `eudic` 可执行文件。

在第一次执行欧路词典任务前，请让 Codex 运行下面的命令。

```sh
eudic help
```

`eudic help` 提供授权、分页、安全写入、输出格式和错误处理说明。Codex 会根据这些说明选择命令，并避免读取授权码、钥匙串、剪贴板或私密输入框的内容。

然后发送正常任务。例如：

> 从我的默认英语生词本里选五个词。逐个考我，等我回答后再给出释义和例句。

也可以先查看生词本。

> 运行 `eudic help`，然后显示我的英语生词本。

Codex 和终端命令使用同一账户下的同一个钥匙串项目。详细的 Codex 示例见[使用指南](docs/getting-started.md)。

## 命令示例

以下示例包含账户写入操作。请只运行你需要的命令。

### 生词本

```sh
eudic studylists list
eudic studylists create "Travel"
eudic studylists rename "$STUDYLIST_ID" "French travel"
eudic studylists delete "$STUDYLIST_ID" "French travel"
```

将 `STUDYLIST_ID` 设置为 `studylists list` 或 `studylists create` 返回的完整 ID。ID `0` 表示默认生词本。

删除生词本时，请同时提供当前名称。这样可以避免误删同名或选错的生词本。

### 单词

```sh
eudic words list 0 --page 0 --page-size 25
eudic words get "take action"
eudic words save "take action" --star 3 --context "She said hello."
eudic words add 0 hello "take action"
eudic words remove 0 hello "take action"
```

如需将一个单词保存到多个生词本，请重复使用 `--category-id`。

```sh
eudic words save hello --category-id 0 --category-id "$STUDYLIST_ID"
```

### 笔记

```sh
eudic notes list --page 0 --page-size 25
eudic notes get hello
eudic notes save hello "A common greeting"
eudic notes delete hello
```

`notes save` 可以替换已有笔记。替换前请先读取当前笔记。

### 语言

默认语言是英语。`--language` 是全局选项，可以放在子命令前或后。

```sh
eudic --language fr studylists list
eudic studylists list --language fr
```

| 值 | 语言 |
| --- | --- |
| `en` | 英语 |
| `fr` | 法语 |
| `de` | 德语 |
| `es` | 西班牙语 |

### 分页

页码从 `0` 开始。默认每页返回 `100` 条记录。

```sh
eudic words list 0 --page 0 --page-size 100
eudic words list 0 --page 1 --page-size 100
```

每次将页码增加 `1`，直到返回的条数少于每页大小。结果不完整时，不能据此判断生词本为空。

### 查看命令帮助

使用全局帮助获取完整工作流。

```sh
eudic help
```

使用命令帮助查看具体选项。

```sh
eudic help words save
eudic words save --help
```

## 输出与退出码

命令行工具将欧路词典返回的 JSON 写入标准输出，将错误写入标准错误。

| 退出码 | 含义 |
| --- | --- |
| `0` | 成功 |
| `1` | 运行时错误 |
| `2` | 参数无效 |

HTTP `204` 响应没有输出，退出码为 `0`。写入请求超时后，请先读取当前数据，再决定是否重试。

## 环境变量

### `EUDIC_API_TOKEN`

这个变量会覆盖 macOS 钥匙串。非 macOS 系统必须使用这个变量。

请勿将授权码直接写入命令。交互式使用时，请优先使用 `eudic auth login`。自动化和脚本应使用密钥管理系统。

### `EUDIC_API_BASE_URL`

这个变量用于修改开发测试使用的 API 地址。请使用 HTTPS 地址。只有回环地址可以使用 HTTP。

官方地址是 `https://api.frdic.com`。只有使用官方地址时，命令行工具才会访问 macOS 钥匙串。

## 更新

再次运行安装命令即可更新。

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer"
```

安装脚本会下载最新发布包，校验文件，替换命令行工具，然后刷新 Codex 插件。macOS 钥匙串中的授权码会保留。

只有需要使用新授权码时，才需要再次运行 `eudic auth login`。

## 卸载

删除命令行工具。

```sh
rm "$HOME/.local/bin/eudic"
```

删除 Codex 插件和市场。

```sh
codex plugin remove eudic
codex plugin marketplace remove eudic-releases
rm -r "$HOME/.local/share/eudic"
```

打开 **钥匙串访问**，查找服务名为 `eudic-cli`、账户名为 `api.frdic.com` 的密码项目，然后删除该项目。

## 常见问题

| 现象 | 处理方法 |
| --- | --- |
| `zsh: command not found: eudic` | 打开新的终端窗口，或运行 `export PATH="$HOME/.local/bin:$PATH"`。 |
| 下载失败 | 检查是否可以访问 GitHub，然后重新运行安装脚本。 |
| 校验失败 | 不要安装该文件。请重新下载发布包。 |
| Codex 插件安装失败 | 运行 `codex --version`，然后重新运行安装脚本。 |
| 登录输入框没有打开 | 在本地终端运行 `eudic auth login`。 |
| 每次请求都询问钥匙串权限 | 检查询问窗口中的请求者是否为 `/usr/bin/security`，然后选择 **始终允许**。 |
| 欧路词典返回 `401` | 重新获取授权码，然后运行 `eudic auth login`。 |
| 欧路词典返回 `403` | 检查欧路词典账户权限。 |
| 欧路词典返回 `429` | 等待速率限制重置。 |
| Codex 找不到 `eudic` | 向 Codex 提供完整路径 `~/.local/bin/eudic`。 |
| 列表为空 | 检查账户、语言和欧路词典同步状态。 |

更完整的安装和使用示例见[详细使用指南](docs/getting-started.md)。

## 开发

提交改动前，请运行下面的检查。

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

报告安全问题前，请阅读 [SECURITY.md](SECURITY.md)。版本变更见 [CHANGELOG.md](CHANGELOG.md)。
