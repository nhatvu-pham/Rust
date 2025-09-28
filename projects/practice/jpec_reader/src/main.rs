use sdl2::pixels::Color;
use sdl2::rect::Point;
use std::time::Duration;
use sdl2::event::Event;
use std::fs::File;
use std::io;
use std::io::prelude::*;

pub fn main() -> io::Result<()> {
    // Read from jpeg file
    let mut image_file = File::open("test.jpg")?;
    let mut buffer = Vec::new();
    match image_file.read_to_end(&mut buffer) {
        Ok(len) => {
            println!("Image file size: {} bytes", len);
            for byte in &buffer {
                println!("{}", byte);
            }
        },
        Err(err) => println!("Error: {}", err),
    };

    // Display the image pixel-by-pixel
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("rust-sdl2 demo", 400, 400)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();

    let mut event_pump = sdl_context.event_pump().unwrap();
    let (w, h) = canvas.output_size().unwrap();
    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();
    'running: for i in 0..w {
        for j in 0..h {
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        ..
                    } => break 'running,
                    _ => {}
                }
            }
            canvas.set_draw_color(Color::RGB(250, 69, 250));
            // For performance, it's probably better to draw a whole bunch of points at once
            match canvas.draw_point(Point::new(i as i32, j as i32)) {
                Ok(_) => {},
                Err(e) => println!("Error drawing point {:?}", e),
            };

            canvas.present();
            ::std::thread::sleep(Duration::new(0, 1_000u32 / 60)); // sloppy FPS limit
        }
    }

    Ok(())
}