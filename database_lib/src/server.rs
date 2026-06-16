use crate::command::Command;
use crate::db::Db;
use mini_redis::{Connection, Frame};
use tokio::net::{TcpListener, TcpStream};

pub async fn run(addr: &str) -> mini_redis::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    let db = Db::new();

    println!("simple_database listening on {addr}");

    loop {
        let (socket, _) = listener.accept().await?;
        let db = db.clone();

        // Each TCP client gets its own async task, all sharing the same DB.
        tokio::spawn(async move {
            if let Err(err) = process(socket, db).await {
                eprintln!("connection error: {err}");
            }
        });
    }
}

async fn process(socket: TcpStream, db: Db) -> mini_redis::Result<()> {
    // mini_redis::Connection reads and writes full RESP frames for us.
    let mut connection = Connection::new(socket);

    while let Some(frame) = connection.read_frame().await? {
        // Bad commands should return a Redis error frame, not crash the server.
        let command = match Command::parse(frame) {
            Ok(command) => command,
            Err(message) => {
                connection.write_frame(&Frame::Error(message)).await?;
                continue;
            }
        };

        // QUIT still writes "OK" before closing the connection.
        let should_quit = command.is_quit();
        let response = command.apply(&db).await;
        connection.write_frame(&response).await?;

        if should_quit {
            break;
        }
    }

    Ok(())
}
