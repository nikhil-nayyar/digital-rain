use std::process::exit;
use std::{thread, time};

use env_logger;
use log::{info, trace, warn};
use nokhwa::{
    Camera, native_api_backend, nokhwa_check,
    pixel_format::RgbFormat,
    query,
    utils::{ApiBackend, CameraInfo, RequestedFormat, RequestedFormatType},
};

use show_image::PixelFormat;
use show_image::{ImageInfo, ImageView, create_window, glam::UVec2};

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
    
    // Create a window with default options and display the image.
    let window = create_window("image", Default::default()).unwrap();

    loop{

        let buffer = camera.frame().unwrap();
        let image = buffer.decode_image::<RgbFormat>().unwrap();

        let image_view = ImageView::new(
            ImageInfo::new(PixelFormat::Rgb8, image.width(), image.height()),
            image.as_raw()
        );

        window.set_image("image-001", image_view).unwrap();
        thread::sleep(time::Duration::from_millis(16));
    }


}
