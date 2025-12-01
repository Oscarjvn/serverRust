use std::net::{TcpListener, TcpStream};
use std::io::{prelude::*, BufReader};
// Importamos el módulo de sistema de archivos
use std::fs; 

fn main() -> std::io::Result<()> {
    // 1. Establecer el Escuchador
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Servidor escuchando en http://127.0.0.1:7878");

    // 2. Manejar las Conexiones
    for stream in listener.incoming() {
        let stream = stream?;
        handle_connection(stream)?;
    }
    Ok(())
}

fn handle_connection(mut stream: TcpStream) -> std::io::Result<()> {
    // 3. Leer la Solicitud
    let buf_reader = BufReader::new(&mut stream);
    let http_request: Vec<_> = buf_reader
        .lines()
        .map(|result| result.unwrap())
        .take_while(|line| !line.is_empty())
        .collect();

    // Verificamos si la solicitud es para la ruta raíz ("/")
    let request_line = &http_request[0];
    println!("Solicitud: {}", request_line);

    let (status_line, filename) = match request_line.as_str() {
        "GET / HTTP/1.1" => ("HTTP/1.1 200 OK", "web.html"),
        _ => ("HTTP/1.1 404 NOT FOUND", "404.html"), // Usamos otro archivo para el 404
    };

    // --- LECTURA DEL ARCHIVO ---
    
    // Intentamos leer el contenido del archivo especificado
    let contents = match fs::read_to_string(filename) {
        Ok(c) => c,
        // Si hay un error al leer (ej. 404.html no existe), retornamos un error básico
        Err(_) => {
            if status_line.contains("404") {
                 // Si es un 404, pero el archivo 404.html tampoco existe, devolvemos un mensaje fijo
                "<h1>Error 404 - No Encontrado</h1>".to_string()
            } else {
                // Para otros errores (aunque deberíamos ser más específicos)
                "<h1>Error interno del servidor</h1>".to_string()
                
            }
        }
    };
    
    // Establecemos la cabecera Content-Type para asegurar que el navegador sepa que es HTML
    let header = format!("Content-Type: text/html");

    // 4. Generar la Respuesta completa
    let response = format!(
        "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
        status_line,
        header,
        contents.len(),
        contents
    );

    // 5. Enviar la Respuesta
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    
    Ok(())
}