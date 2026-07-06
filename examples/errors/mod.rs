pub enum Error {
    GlfwInitError(glfw::InitError),
    CreateWindowError,
    GLLoadFuncError,
    ImguiError(imgui::Error),
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::GlfwInitError(description) => {
                write!(f, "Failed to initialize glfw\n{}", description)
            }
            Error::CreateWindowError => {
                write!(f, "Failed to create glfw window")
            }
            Error::GLLoadFuncError => {
                write!(f, "Failed to initialize gl")
            }
            Error::ImguiError(description) => {
                write!(f, "{}", description)
            }
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<glfw::InitError> for Error {
    fn from(description: glfw::InitError) -> Self {
        Error::GlfwInitError(description)
    }
}

impl From<imgui::Error> for Error {
    fn from(description: imgui::Error) -> Self {
        Error::ImguiError(description)
    }
}

pub struct Result<T, E>(std::result::Result<T, E>);

impl<T, E> From<std::result::Result<T, E>> for Result<T, E> {
    fn from(value: std::result::Result<T, E>) -> Self {
        Self(value)
    }
}

impl<T, E> std::process::Termination for Result<T, E> where T: std::process::Termination, E: std::fmt::Debug {
    fn report(self) -> std::process::ExitCode {
        match self.0 {
            Ok(val) => val.report(),
            Err(err) => {
                log::error!("{:?}", err);
                std::process::ExitCode::FAILURE
            },
        }
    }
}