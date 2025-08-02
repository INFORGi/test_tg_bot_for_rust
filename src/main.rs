use teloxide::{prelude::*, types::{Message, ChatId}, Bot};
use pretty_env_logger;
use log;
use tokio::sync::oneshot::{self, Sender};
use tokio::time::{sleep, Duration};

#[derive(Clone)]
enum Command {
    Start,
    Stop,
    Help,
}

impl Command {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "/start" => Some(Command::Start),
            "/stop" => Some(Command::Stop),
            "/help" => Some(Command::Help),
            _ => None,
        }
    }
}

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    log::info!("Бот запускается...");

    let bot = Bot::from_env();

    bot.set_my_commands(vec![
        teloxide::types::BotCommand {
            command: "/start".to_string(),
            description: "Запустить бота".to_string(),
        },
        teloxide::types::BotCommand {
            command: "/stop".to_string(),
            description: "Остановить бота".to_string(),
        },
        teloxide::types::BotCommand {
            command: "/help".to_string(),
            description: "Показать справку".to_string(),
        },
    ])
    .await
    .expect("Failed to set commands");

    log::info!("Команды установлены");

    let handler = dptree::entry()
        .branch(Update::filter_message().endpoint(message_handler));

    Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

async fn message_handler(bot: Bot, msg: Message) -> ResponseResult<()> {
    static mut CANCEL: Option<Sender<()>> = None;

    if let Some(text) = msg.text() {
        if let Some(command) = Command::parse(text) {
            match command {
                Command::Start => {
                    bot.send_message(msg.chat.id, "Бот запущен!").await?;
                    bot.send_message(msg.chat.id, "Начинаю обратный отсчет:").await?;

                    let (tx, rx) = oneshot::channel();
                    unsafe { CANCEL = Some(tx); }

                    tokio::spawn(countdown(10, bot.clone(), msg.chat.id, rx));
                }
                Command::Stop => {
                    if let Some(cancel) = unsafe { CANCEL.take() } {
                        let _ = cancel.send(());
                        bot.send_message(msg.chat.id, "Отсчёт остановлен.").await?;
                    } else {
                        bot.send_message(msg.chat.id, "Отсчёт не запущен.").await?;
                    }
                }
                Command::Help => {
                    bot.send_message(msg.chat.id, "Команды: /start, /stop, /help").await?;
                }
            }
        }
    }
    Ok(())
}

async fn countdown(num: u32, bot: Bot, chat_id: ChatId, mut cancel: oneshot::Receiver<()>) -> ResponseResult<()> {
    for i in (1..=num).rev() {
        if tokio::select! {
            _ = &mut cancel => {
                bot.send_message(chat_id, "Отсчёт прерван.").await?;
                return Ok(());
            }
            _ = sleep(Duration::from_secs(1)) => false
        } {
            return Ok(());
        }

        bot.send_message(chat_id, format!("{}...", i)).await?;
    }

    bot.send_message(chat_id, "Обратный отсчёт завершен!").await?;
    Ok(())
}