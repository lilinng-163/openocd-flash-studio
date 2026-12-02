use eframe::egui;
use openocd_flash_studio::{Bundle, Catalog};
use std::{
    collections::VecDeque,
    io::{self, BufRead, BufReader, Read},
    process::{Child, Stdio},
    sync::mpsc::{self, Receiver, Sender},
    thread,
};
use tempfile::TempDir;

pub struct Session {
    child: Child,
    dir: TempDir,
    retry_cmd: Option<std::process::Command>,
    ctx: egui::Context,
    lines: Receiver<String>,
    tx: Sender<String>,
    pub log: VecDeque<String>,
    pub status: String,
    pub active: bool,
}
fn reader(pipe: impl Read + Send + 'static, sender: Sender<String>, ctx: egui::Context) {
    thread::spawn(move || {
        for mut bytes in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
            if sender
                .send(String::from_utf8_lossy(&bytes).into_owned())
                .is_err()
            {
                break;
            }
            ctx.request_repaint();
        }
    });
}
impl Session {
    pub fn start(job: &Bundle, catalog: &Catalog, ctx: &egui::Context) -> io::Result<Self> {
        let (dir, mut cmd) = job.invocation(catalog)?;
        let retry_file = dir.path().join("retry.flag");
        cmd.env("OFS_RETRY_FILE", &retry_file);
        let mut retry_cmd = std::process::Command::new(cmd.get_program());
        retry_cmd
            .args(cmd.get_args())
            .env("OFS_ARGC", "0")
            .env(
                "OFS_RESET_OVERRIDE",
                "reset_config srst_only connect_assert_srst",
            );
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
            retry_cmd.creation_flags(0x08000000);
        }
        let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let (tx, rx) = mpsc::channel();
        reader(child.stdout.take().unwrap(), tx.clone(), ctx.clone());
        reader(child.stderr.take().unwrap(), tx.clone(), ctx.clone());
        Ok(Self {
            child,
            dir,
            retry_cmd: Some(retry_cmd),
            ctx: ctx.clone(),
            lines: rx,
            tx,
            log: VecDeque::new(),
            status: "运行中".into(),
            active: true,
        })
    }
    pub fn poll(&mut self) {
        for line in self.lines.try_iter() {
            if self.log.len() >= 1500 {
                self.log.pop_front();
            }
            self.log.push_back(line);
        }
        if self.active {
            match self.child.try_wait() {
                Ok(Some(status)) => {
                    let retry_file = self.dir.path().join("retry.flag");
                    if !status.success()
                        && retry_file.is_file()
                        && let Some(mut retry_cmd) = self.retry_cmd.take()
                    {
                        let _ = std::fs::remove_file(&retry_file);
                        self.log.push_back(
                            "[OpenOCD Flash Studio] 普通连接失败，自动切换为复位下连接 (connect_assert_srst) 重试...".into(),
                        );
                        match retry_cmd
                            .stdout(Stdio::piped())
                            .stderr(Stdio::piped())
                            .spawn()
                        {
                            Ok(mut child) => {
                                reader(
                                    child.stdout.take().unwrap(),
                                    self.tx.clone(),
                                    self.ctx.clone(),
                                );
                                reader(
                                    child.stderr.take().unwrap(),
                                    self.tx.clone(),
                                    self.ctx.clone(),
                                );
                                self.child = child;
                                self.status = "自动切换为复位下连接重试中".into();
                                return;
                            }
                            Err(e) => {
                                self.active = false;
                                self.status = format!("重试启动失败：{e}");
                                return;
                            }
                        }
                    }
                    self.active = false;
                    self.status = format!("已退出 · {}", status.code().unwrap_or(-1));
                }
                Err(e) => {
                    self.status = e.to_string();
                }
                Ok(None) => {}
            }
        }
    }
    pub fn stop(&mut self) {
        if self.active
            && let Err(e) = self.child.kill()
        {
            self.status = e.to_string();
        }
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        if self.active {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
