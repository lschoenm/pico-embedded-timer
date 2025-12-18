#![no_std]
#![no_main]

// Essentials
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};

use embassy_futures::select::{Either, select};
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::pwm::{Config, Pwm, SetDutyCycle};
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Traffic light
    let mut led_red = Pwm::new_output_b(p.PWM_SLICE2, p.PIN_5, Config::default());
    let mut led_yellow = Pwm::new_output_b(p.PWM_SLICE1, p.PIN_3, Config::default());
    let mut led_green = Pwm::new_output_b(p.PWM_SLICE0, p.PIN_1, Config::default());

    // DIP Switch
    let slider_1 = Input::new(p.PIN_10, Pull::Up);
    let slider_2 = Input::new(p.PIN_11, Pull::Up);
    let slider_3 = Input::new(p.PIN_12, Pull::Up);
    let slider_4 = Input::new(p.PIN_13, Pull::Up);

    // Button
    let mut button = Input::new(p.PIN_28, Pull::Up);

    let mut countdown_time = get_time_sum_from_slider(&slider_1, &slider_2, &slider_3, &slider_4);
    let mut remaining_time = Duration::from_secs(0);

    loop {
        while remaining_time > Duration::from_secs(0) {
            // Set to lower value to increase resolution (including subtraction below!)
            let timeout = Timer::after(Duration::from_millis(100));
            let button_press = button.wait_for_low();

            match select(timeout, button_press).await {
                // Timer expired -> decrement countdown
                Either::First(_) => {
                    remaining_time -= Duration::from_millis(100);
                }
                // Button pressed -> reduce countdown to zero
                Either::Second(_) => {
                    countdown_time =
                        get_time_sum_from_slider(&slider_1, &slider_2, &slider_3, &slider_4);
                    remaining_time = Duration::from_secs(0);
                }
            }

            // Set LED colors based on remaining time
            let total_fade_time = countdown_time / 3;
            if remaining_time <= Duration::from_secs(0) {
                // Timer expired → Blink LED
                for _ in 0..10 {
                    led_red.set_duty_cycle_fully_on().unwrap();
                    led_yellow.set_duty_cycle_fully_on().unwrap();
                    led_green.set_duty_cycle_fully_on().unwrap();
                    Timer::after(Duration::from_millis(100)).await;
                    led_red.set_duty_cycle_fully_off().unwrap();
                    led_yellow.set_duty_cycle_fully_off().unwrap();
                    led_green.set_duty_cycle_fully_off().unwrap();
                    Timer::after(Duration::from_millis(100)).await;
                }

                // Set LED colors based on remaining time
            } else if remaining_time < countdown_time / 3 {
                let elapsed_fade_time = countdown_time / 3 - remaining_time;
                let fade_percentage =
                    100 - (elapsed_fade_time.as_millis() * 100 / total_fade_time.as_millis());

                led_red.set_duty_cycle_fully_off().unwrap();
                led_yellow.set_duty_cycle_fully_off().unwrap();
                led_green
                    .set_duty_cycle_percent(fade_percentage as u8)
                    .unwrap();
            } else if remaining_time < countdown_time * 2 / 3 {
                let elapsed_fade_time = countdown_time * 2 / 3 - remaining_time;
                let fade_percentage =
                    100 - (elapsed_fade_time.as_millis() * 100 / total_fade_time.as_millis());

                led_red.set_duty_cycle_fully_off().unwrap();
                led_yellow
                    .set_duty_cycle_percent(fade_percentage as u8)
                    .unwrap();
                led_green.set_duty_cycle_fully_on().unwrap();
            } else {
                // Time passed in the first third
                let elapsed_fade_time = countdown_time - remaining_time;
                let fade_percentage =
                    100 - (elapsed_fade_time.as_millis() * 100 / total_fade_time.as_millis());

                led_red
                    .set_duty_cycle_percent(fade_percentage as u8)
                    .unwrap();
                led_yellow.set_duty_cycle_fully_on().unwrap();
                led_green.set_duty_cycle_fully_on().unwrap();
            }
        }

        // If the button is pressed, restart the countdown
        button.wait_for_low().await;
        countdown_time = get_time_sum_from_slider(&slider_1, &slider_2, &slider_3, &slider_4);
        remaining_time = countdown_time;
        // Brief delay to prevent double presses
        Timer::after(Duration::from_millis(500)).await;
    }
}

/// This function reads the slider states, converts them to time and returns the sum
fn get_time_sum_from_slider(
    slider_1: &Input,
    slider_2: &Input,
    slider_3: &Input,
    slider_4: &Input,
) -> Duration {
    // Define the base time and times for the sliders (in seconds)
    let slider_times = (60, 120, 180, 240);
    let base_time = 0;

    // Set a base value
    let mut sum = Duration::from_secs(base_time);

    // Add time based on slider states
    if slider_1.is_low() {
        sum += Duration::from_secs(slider_times.0);
    }
    if slider_2.is_low() {
        sum += Duration::from_secs(slider_times.1);
    }
    if slider_3.is_low() {
        sum += Duration::from_secs(slider_times.2);
    }
    if slider_4.is_low() {
        sum += Duration::from_secs(slider_times.3);
    }

    sum
}

/// Custom LED brightness correction lookup table for int percentages
/// /!\ Warning, seems to lead to bugs
const _BRIGTHNESS_CORRECTION: [u8; 100] = [
    0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 8, 8, 8, 9, 9, 9,
    10, 10, 10, 10, 11, 11, 11, 12, 12, 12, 12, 13, 13, 13, 14, 14, 14, 14, 15, 15, 15, 16, 16, 16,
    17, 17, 17, 17, 18, 19, 20, 21, 22, 23, 25, 26, 27, 29, 30, 32, 33, 35, 37, 38, 40, 42, 44, 46,
    48, 50, 52, 54, 57, 59, 61, 64, 67, 69, 72, 75, 78, 81, 84, 87, 90, 93, 97, 100,
];
