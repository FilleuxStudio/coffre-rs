fn main() {
    // Integre l'icone a l'executable Windows (visible dans l'explorateur et la barre des taches).
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "Coffre");
        res.set("FileDescription", "Coffre - gestionnaire de mots de passe portable");
        res.compile().expect("impossible d'intégrer l'icône");
    }
}
