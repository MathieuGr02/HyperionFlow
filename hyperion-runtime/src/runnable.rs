use hyperion_core::components::component::{Component, TaskComponent};

pub trait Runnable: Send {
    type Output: Send;

    fn run(&mut self) -> Self::Output;
}

impl<T, ES, ER> Runnable for TaskComponent<T, ES, ER>
where
    T: Component + Send,
    ES: Send,
    ER: Send,
{
    type Output = ();

    fn run(&mut self) -> Self::Output {
        self.component.main_loop(ctx)
        todo!()
    }
}
