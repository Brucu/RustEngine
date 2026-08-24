use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId}
};

// App trzyma stan aplikacji. Na razie tylko okno.
// Option <> bo na starcie przed resumed okno jeszcze nie istnieje

#[derive(Default)]
struct App {
    window: Option<Window>,
}

// To jest interfejs, który winit wymaga żeby zaimplementować
// Winit sam woła te metody, kiedy coś sie dzieje

impl ApplicationHandler for App {
    // Wołane raz na starcie - tu tworzy się okno
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attrs = Window::default_attributes().with_title("Mój Silnik 2D");
        self.window = Some(event_loop.create_window(attrs).unwrap());
    }

    // Wołanie za każdym razem jak coś sie dzieje z oknem
    // (Kliknięcie x, zmiana rozmiaru, ruch myszy, itd.)

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    )
    {
        match event {
            WindowEvent::CloseRequested => {
                println!("Zamykam okno...");
                event_loop.exit();
            }
            _=> {}
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::default();
    event_loop.run_app(&mut app).unwrap();
}