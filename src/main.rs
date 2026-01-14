use std::process::exit;
use std::{thread, time};

use env_logger;
use log::{info, trace, warn};
use nokhwa::pixel_format::LumaFormat;
use nokhwa::{
    Camera, native_api_backend, nokhwa_check,
    pixel_format::RgbFormat,
    query,
    utils::{ApiBackend, CameraInfo, RequestedFormat, RequestedFormatType},
};

use image::{ImageBuffer, Luma};

use terminal_size::{Width, Height, terminal_size};

use show_image::PixelFormat;
use show_image::{ImageInfo, ImageView, create_window, glam::UVec2};


fn generate_grayscale(){
}

fn naive_decimation(input: &ImageBuffer<Luma<u8>, Vec<u8>>) -> ImageBuffer<Luma<u8>, Vec<u8>> {

    let size = terminal_size();

    let (t_x,t_y): (u32, u32) = match size {
        Some((w, h)) => (w.0 as u32,h.0 as u32),
        None => panic!("unable to get terminal size"),
    };

    let k_x = input.width() / t_x;
    let k_y = input.height() / t_y;

    let mut output:ImageBuffer<Luma<u8>, Vec<u8>> = ImageBuffer::new(t_x, t_y);

    for x in 0..t_x {
        for y in 0..t_y {

            let i_x: u32 = k_x * x;
            let i_y: u32 = k_y * y;

            output.put_pixel(x, y, input.get_pixel(i_x, i_y).clone());
            // trace!("copying ({},{}) to ({}, {})", i_x, i_y, x, y);
        }
    }

    output

}

#[show_image::main]
fn main() {
    env_logger::init();
    info!("starting program");

    if nokhwa_check() {
        info!("nokwha LOADED");
    } else {
        todo!()
        //nokhwa_initialize({true});
    }

    let api_backend = native_api_backend().unwrap();
    info!("API Backend: {}", api_backend);

    let mut devices: Option<Vec<CameraInfo>> = None;
    match api_backend {
        ApiBackend::Video4Linux => {
            devices = Some(query(api_backend).unwrap());
        }
        _ => {}
    }

    let device = match &devices {
        Some(ds) => {
            info!("FOUND {} DEVICES: ", ds.len());
            for d in ds.iter() {
                trace! {"{:?}",d};
            }
            devices.as_ref().unwrap().iter().last().unwrap()
        }
        None => {
            warn!("no devices found, exiting...");
            exit(1);
        }
    };

    info!("USING {:?}", device);

    let mut camera = match Camera::new(
        device.index().clone(),
        RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestResolution),
    ) {
        Ok(c) => c,
        Err(e) => {
            warn!("issue creating camera");
            warn!("{}", e);
            exit(1);
        }
    };

    info!("starting main loop");

    _ = camera.open_stream();
    
    // Create a window with default options and display the image.Mono8
    let window = create_window("image", Default::default()).unwrap();
    let window_decimation = create_window("image_decimation", Default::default()).unwrap();

    loop{

        let buffer = camera.frame().unwrap();
        let image = buffer.decode_image::<LumaFormat>().unwrap();
        let image_decimation: ImageBuffer<Luma<u8>, Vec<u8>> = naive_decimation(&image);

        let image_view = ImageView::new(
            ImageInfo::new(PixelFormat::Mono8, image.width(), image.height()),
            image.as_raw()
        );

        let image_view_decimation = ImageView::new(
            ImageInfo::new(PixelFormat::Mono8, image_decimation.width(), image_decimation.height()),
            image_decimation.as_raw()
        );

        window.set_image("image-001", image_view).unwrap();
        window_decimation.set_image("image-002", image_view_decimation).unwrap();


        thread::sleep(time::Duration::from_millis(16));
    }


}
