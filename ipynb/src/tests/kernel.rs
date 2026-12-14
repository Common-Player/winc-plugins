//! 真实的内核，能启动时才测试。把 `WINC_IPYNB_TEST_PYTHON` 设为装有 ipykernel 的 Python，否
//! 则使用环境中的 `python3` 内核。没有可用内核时测试什么也不做。

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::collector::{CollectorId, Collectors};
use crate::kernel::spec::{self, Spec};
use crate::kernel::{Event, Kernel, Launch, Process};

fn python_spec() -> Option<Spec> {
    let mut spec = spec::find_all().remove("python3").unwrap_or_else(|| Spec {
        name: "python3".to_owned(),
        dir: PathBuf::new(),
        argv: Vec::new(),
        display_name: "Python 3".to_owned(),
        language: "python".to_owned(),
        env: Vec::new(),
        interrupt_message: false,
    });
    if let Some(python) = std::env::var_os("WINC_IPYNB_TEST_PYTHON") {
        let python = python.to_string_lossy().into_owned();
        spec.argv = [
            python.as_str(),
            "-m",
            "ipykernel_launcher",
            "-f",
            "{connection_file}",
        ]
        .map(str::to_owned)
        .to_vec();
    }
    (!spec.argv.is_empty()).then_some(spec)
}

struct Running {
    kernel: Kernel,
    rx: Receiver<Event>,
    collectors: Collectors,
    collector: CollectorId,
    statuses: Vec<String>,
    finished: Vec<(String, Value)>,
    failed: Vec<String>,
    answer: Option<String>,
    prompts: Vec<(String, bool)>,
}

impl Running {
    fn start() -> Option<Self> {
        let (tx, rx) = mpsc::channel();
        let emit = Arc::new(move |event| {
            let _ = tx.send(event);
        });
        let process = Process::start(
            Launch {
                spec: python_spec()?,
                cwd: None,
            },
            emit,
        );
        let mut collectors = Collectors::default();
        let collector = collectors.create();
        let mut running = Self {
            kernel: Kernel::new(Box::new(process)),
            rx,
            collectors,
            collector,
            statuses: Vec::new(),
            finished: Vec::new(),
            failed: Vec::new(),
            answer: None,
            prompts: Vec::new(),
        };
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            match running
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(Event::Ready) => {
                    running.kernel.ready();
                    return Some(running);
                }
                Ok(Event::Failed(_)) | Err(_) => return None,
                Ok(_) => {}
            }
        }
    }

    /// 处理事件，直到 `done` 成立或超时。
    fn pump(&mut self, limit: Duration, done: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + limit;
        while !done(self) {
            match self
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok(event) => self.handle(event),
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Iopub(msg) => {
                let state = (msg.msg_type == "status")
                    .then(|| msg.content["execution_state"].as_str().map(str::to_owned))
                    .flatten();
                if let Some(state) = &state
                    && self.kernel.report(state)
                {
                    self.statuses.push(state.clone());
                }
                self.collectors.handle(self.collector, &msg);
                if state.as_deref() == Some("idle")
                    && let Some(parent) = &msg.parent_id
                {
                    self.finished.extend(self.kernel.idle(parent));
                }
            }
            Event::Shell(msg) => self.finished.extend(self.kernel.shell_reply(&msg)),
            Event::Stdin(msg) => {
                if msg.msg_type == "input_request" {
                    let prompt = msg.content["prompt"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    self.prompts.push((prompt, msg.content["password"] == true));
                    if let Some(answer) = self.answer.clone() {
                        self.kernel.send_input_reply(&answer);
                    }
                }
            }
            Event::Dead => {
                self.failed.extend(self.kernel.mark_dead());
                self.statuses.push("dead".to_owned());
            }
            Event::Ready => {
                if self.kernel.ready() {
                    self.statuses.push("idle".to_owned());
                }
            }
            Event::Failed(_) => {}
        }
    }

    /// 运行代码并返回内核的应答。
    fn run(&mut self, code: &str) -> Value {
        self.collectors.reset(self.collector);
        let id = self
            .kernel
            .execute(code, false, true, true)
            .expect("a kernel that runs");
        self.collectors.bind(self.collector, &id);
        self.pump(Duration::from_secs(10), |s| {
            s.finished.iter().any(|(i, _)| *i == id)
        });
        let reply = self
            .finished
            .iter()
            .find(|(i, _)| *i == id)
            .map(|(_, r)| r.clone());
        let reply = reply.expect("the kernel replied");
        self.collectors
            .set_execution_count(self.collector, reply["execution_count"].clone());
        reply
    }
}

#[test]
fn a_python_kernel_runs_code_answers_input_and_ends_cleanly() {
    let Some(mut k) = Running::start() else {
        return;
    };
    let reply = k.run("print('a'); print('b')\n1+1");
    assert_eq!(reply["status"], "ok");
    let outputs = k.collectors.outputs(k.collector).to_vec();
    assert_eq!(
        outputs[0],
        json!({"output_type": "stream", "name": "stdout", "text": "a\nb\n"})
    );
    assert_eq!(outputs[1]["output_type"], "execute_result");
    assert_eq!(outputs[1]["data"]["text/plain"], "2");
    assert_eq!(outputs[1]["execution_count"], reply["execution_count"]);
    assert_eq!(k.kernel.status, "idle");

    let reply = k.run("1/0");
    assert_eq!(
        (reply["status"].clone(), reply["ename"].clone()),
        (json!("error"), json!("ZeroDivisionError"))
    );
    let outputs = k.collectors.outputs(k.collector).to_vec();
    let error = outputs.last().unwrap();
    assert_eq!(error["output_type"], "error");
    assert!(!error["traceback"].as_array().unwrap().is_empty());

    k.answer = Some("yes".to_owned());
    let reply = k.run("print(input('x? '))");
    assert_eq!(reply["status"], "ok");
    assert_eq!(k.prompts, [("x? ".to_owned(), false)]);
    assert_eq!(
        k.collectors.outputs(k.collector).last().unwrap()["text"],
        "yes\n"
    );

    // 中断会让正在运行的单元格以内核的错误结束。
    k.collectors.reset(k.collector);
    let id = k
        .kernel
        .execute(
            "import time\nprint('go', flush=True)\ntime.sleep(30)",
            false,
            true,
            true,
        )
        .unwrap();
    k.collectors.bind(k.collector, &id);
    k.pump(Duration::from_secs(10), |s| {
        s.collectors.get(s.collector).is_some_and(|c| c.size > 0)
    });
    k.kernel.interrupt();
    k.pump(Duration::from_secs(10), |s| {
        s.finished.iter().any(|(i, _)| *i == id)
    });
    let reply = k
        .finished
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, r)| r.clone())
        .expect("a reply");
    assert_eq!(
        (reply["status"].clone(), reply["ename"].clone()),
        (json!("error"), json!("KeyboardInterrupt"))
    );

    // 重启会使等待中的内容失败并清除状态。
    k.run("x = 1");
    k.collectors.reset(k.collector);
    let waiting = k
        .kernel
        .execute(
            "import time\nprint('go', flush=True)\ntime.sleep(30)",
            false,
            true,
            true,
        )
        .unwrap();
    k.collectors.bind(k.collector, &waiting);
    k.pump(Duration::from_secs(10), |s| {
        s.collectors.get(s.collector).is_some_and(|c| c.size > 0)
    });
    let failed = k.kernel.restart().expect("a restart");
    assert_eq!(failed, [waiting]);
    k.pump(Duration::from_secs(30), |s| s.kernel.status == "idle");
    assert!(k.statuses.iter().any(|s| s == "restarting") || k.kernel.status == "idle");
    let reply = k.run("x");
    assert_eq!(
        (reply["status"].clone(), reply["ename"].clone()),
        (json!("error"), json!("NameError"))
    );

    // 进程死亡会使等待它的执行失败。
    let id = k
        .kernel
        .execute("import os\nos._exit(1)", false, true, true)
        .unwrap();
    k.pump(Duration::from_secs(10), |s| s.failed.contains(&id));
    assert!(k.failed.contains(&id));
    assert_eq!(k.kernel.status, "dead");
    assert_eq!(k.statuses.last().map(String::as_str), Some("dead"));
    assert!(k.kernel.execute("1", false, true, true).is_err());

    assert!(k.kernel.shutdown().is_empty());
    assert!(k.kernel.shutdown().is_empty());
    assert_eq!(k.kernel.status, "dead");
    crate::kernel::wait_for_kernels();
}
