
use rumqttc::{MqttOptions, Client, QoS};
use std::{thread, time::Duration};

fn main() {
    // MQTT broker settings
    let mut mqttoptions = MqttOptions::new("mqtt_pub", "localhost", 1883);
    mqttoptions.set_keep_alive(Duration::from_secs(60));

    let (mut client, mut connection) = Client::new(mqttoptions, 10);

    // Topics and initial values
    let mut values = vec![
        ("sensors/temperature", 20.0),
        ("sensors/humidity", 50.0),
        ("sensors/pressure", 1013.0),
    ];

    // Spawn a thread to handle incoming packets (required by rumqttc)
    std::thread::spawn(move || {
        for _ in connection.iter() {
            // Just keep the connection alive
        }
    });

    loop {
        // Change values a bit
        for (topic, value) in values.iter_mut() {
            *value += (rand_delta() - 0.5) * 2.0; // small random change
            let payload = format!("{:.2}", value);
            client.publish(topic.to_string(), QoS::AtLeastOnce, false, payload).unwrap();
            println!("Published {} to {}", value, topic);
        }
        thread::sleep(Duration::from_secs(15));
    }
}

// Simple random delta for demo (not cryptographically secure)
fn rand_delta() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().subsec_nanos();
    (nanos % 1000) as f64 / 1000.0
}
