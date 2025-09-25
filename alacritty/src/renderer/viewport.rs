use std::time::Instant;

/// A viewport represents a scrollable view into terminal content
#[derive(Debug, Clone)]
pub struct Viewport {
    /// Unique identifier for this viewport
    pub id: ViewportId,

    /// Physical bounds of this viewport in pixels
    pub bounds: Rectangle,

    /// Current scroll position with sub-pixel precision
    pub scroll_offset: Point2D,

    /// Range of terminal content visible in this viewport
    pub content_range: TextRange,

    /// Smooth scrolling physics state
    pub scroll_physics: ScrollPhysics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViewportId(pub u32);

#[derive(Debug, Clone)]
pub struct Rectangle {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct TextRange {
    pub start_line: usize,
    pub end_line: usize,
    pub start_col: usize,
    pub end_col: usize,
}

/// Physics-based smooth scrolling system
#[derive(Debug, Clone)]
pub struct ScrollPhysics {
    /// Current position (pixels)
    pub position: f32,

    /// Current velocity (pixels per second)
    pub velocity: f32,

    /// Target position we're animating towards
    pub target: f32,

    /// Last update timestamp
    pub last_update: Option<Instant>,

    /// Whether we're currently animating
    pub animating: bool,
}

impl ScrollPhysics {
    pub fn new() -> Self {
        Self {
            position: 0.0,
            velocity: 0.0,
            target: 0.0,
            last_update: None,
            animating: false,
        }
    }

    /// Add scroll input (e.g., from mouse wheel)
    pub fn add_scroll_input(&mut self, delta_pixels: f32) {
        // Add to target position for smooth animation
        self.target += delta_pixels;

        // If the delta is large, also add some velocity for momentum
        if delta_pixels.abs() > 50.0 {
            self.velocity += delta_pixels * 0.1; // Momentum factor
        }

        self.animating = true;
        self.last_update = Some(Instant::now());
    }

    /// Update animation frame - returns true if still animating
    pub fn update_animation(&mut self) -> bool {
        let now = Instant::now();

        let dt = if let Some(last) = self.last_update {
            now.duration_since(last).as_secs_f32().min(0.016) // Cap at 60fps
        } else {
            0.016 // Assume 60fps for first frame
        };

        self.last_update = Some(now);

        if !self.animating {
            return false;
        }

        // Spring physics for smooth animation
        let spring_strength = 15.0;  // How quickly we approach target
        let damping = 0.8;          // Velocity damping to prevent overshoot

        // Calculate spring force towards target
        let spring_force = (self.target - self.position) * spring_strength;

        // Update velocity with spring force and damping
        self.velocity = (self.velocity + spring_force * dt) * damping;

        // Update position
        self.position += self.velocity * dt;

        // Check if we're close enough to stop animating
        let distance_to_target = (self.target - self.position).abs();
        let velocity_threshold = 1.0; // pixels per second
        let distance_threshold = 0.5; // pixels

        if distance_to_target < distance_threshold && self.velocity.abs() < velocity_threshold {
            self.position = self.target;
            self.velocity = 0.0;
            self.animating = false;
            return false;
        }

        true // Still animating
    }

    /// Get current scroll offset for rendering
    pub fn current_offset(&self) -> f32 {
        self.position
    }

    /// Reset physics state
    pub fn reset(&mut self) {
        self.position = 0.0;
        self.velocity = 0.0;
        self.target = 0.0;
        self.animating = false;
        self.last_update = None;
    }
}

/// Viewport-based renderer that supports smooth scrolling and multiple panes
#[derive(Debug)]
pub struct ViewportRenderer {
    /// List of active viewports (panes)
    pub viewports: Vec<Viewport>,

    /// Currently active/focused viewport
    pub active_viewport: ViewportId,

    /// Next viewport ID to assign
    next_viewport_id: u32,
}

impl ViewportRenderer {
    pub fn new() -> Self {
        let mut renderer = Self {
            viewports: Vec::new(),
            active_viewport: ViewportId(0),
            next_viewport_id: 1,
        };

        // Create initial viewport (full screen)
        let initial_viewport = Viewport {
            id: ViewportId(0),
            bounds: Rectangle { x: 0.0, y: 0.0, width: 800.0, height: 600.0 },
            scroll_offset: Point2D { x: 0.0, y: 0.0 },
            content_range: TextRange { start_line: 0, end_line: 50, start_col: 0, end_col: 80 },
            scroll_physics: ScrollPhysics::new(),
        };

        renderer.viewports.push(initial_viewport);
        renderer
    }

    /// Create a new viewport (split pane)
    pub fn create_viewport(&mut self, bounds: Rectangle) -> ViewportId {
        let id = ViewportId(self.next_viewport_id);
        self.next_viewport_id += 1;

        let viewport = Viewport {
            id,
            bounds,
            scroll_offset: Point2D { x: 0.0, y: 0.0 },
            content_range: TextRange { start_line: 0, end_line: 50, start_col: 0, end_col: 80 },
            scroll_physics: ScrollPhysics::new(),
        };

        self.viewports.push(viewport);
        id
    }

    /// Update viewport bounds (for window resize, pane splits, etc.)
    pub fn update_viewport_bounds(&mut self, viewport_id: ViewportId, bounds: Rectangle) {
        if let Some(viewport) = self.viewports.iter_mut().find(|v| v.id == viewport_id) {
            viewport.bounds = bounds;
        }
    }

    /// Add scroll input to the active viewport
    pub fn add_scroll_input(&mut self, delta_pixels: f32) {
        if let Some(viewport) = self.viewports.iter_mut().find(|v| v.id == self.active_viewport) {
            viewport.scroll_physics.add_scroll_input(delta_pixels);
        }
    }

    /// Update all viewport animations - returns true if any are still animating
    pub fn update_animations(&mut self) -> bool {
        let mut still_animating = false;

        for viewport in &mut self.viewports {
            if viewport.scroll_physics.update_animation() {
                still_animating = true;
            }
        }

        still_animating
    }

    /// Get the active viewport
    pub fn active_viewport(&self) -> Option<&Viewport> {
        self.viewports.iter().find(|v| v.id == self.active_viewport)
    }

    /// Get mutable reference to active viewport
    pub fn active_viewport_mut(&mut self) -> Option<&mut Viewport> {
        self.viewports.iter_mut().find(|v| v.id == self.active_viewport)
    }

    /// Set the active viewport
    pub fn set_active_viewport(&mut self, viewport_id: ViewportId) {
        if self.viewports.iter().any(|v| v.id == viewport_id) {
            self.active_viewport = viewport_id;
        }
    }

    /// Get current scroll offset for the active viewport
    pub fn current_scroll_offset(&self) -> f32 {
        if let Some(viewport) = self.active_viewport() {
            viewport.scroll_physics.current_offset()
        } else {
            0.0
        }
    }
}

impl Default for ViewportRenderer {
    fn default() -> Self {
        Self::new()
    }
}