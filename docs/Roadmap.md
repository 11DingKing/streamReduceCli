# Roadmap: stream-reduce

## Phase 1: Core Infrastructure
- [x] 1.1 Git 初始化 & .gitignore
- [x] 1.2 Cargo.toml 依赖配置
- [x] 1.3 Docker 骨架 (Dockerfile + docker-compose.yml)
- [x] 1.4 项目目录结构

## Phase 2: Math Kernel (src/metrics.rs)
- [x] 2.1 `SecondHistogram` - 单秒直方图封装
- [x] 2.2 `WindowHistogram` - 滑动窗口管理器
- [x] 2.3 `rotate()` - 窗口滚动逻辑
- [x] 2.4 `snapshot()` - 获取当前统计快照
- [x] 2.5 单元测试覆盖

## Phase 3: Parser (src/parser.rs)
- [x] 3.1 `ValueParser` - Regex 封装
- [x] 3.2 `parse_line()` - 行解析 -> Result<Option<u64>>
- [x] 3.3 边缘情况处理（匹配失败、非数字）
- [x] 3.4 单元测试覆盖

## Phase 4: Pipeline (src/pipeline.rs)
- [x] 4.1 Channel 定义（Ingest -> Parse -> Aggregate）
- [x] 4.2 Thread A: Stdin Ingest
- [x] 4.3 Thread B: Parse Worker
- [x] 4.4 Thread C: Aggregator (带窗口滚动)
- [x] 4.5 Thread D: Output Renderer
- [x] 4.6 Ctrl+C 信号处理

## Phase 5: CLI Entry (src/main.rs)
- [x] 5.1 Clap 参数定义
- [x] 5.2 启动 Pipeline
- [x] 5.3 错误处理 & 退出码

## Phase 6: Docker & Delivery
- [x] 6.1 Multi-stage Dockerfile (跨平台 ARM64/AMD64)
- [x] 6.2 docker-compose.yml 示例
- [x] 6.3 README.md
- [x] 6.4 SelfTestReport.md

## QA & Audit
- [x] 单元测试 15/15 通过
- [x] 冒烟测试 7/7 通过
- [x] Docker 构建验证通过
- [x] 审计评估通过
- [x] 最终交付完成
