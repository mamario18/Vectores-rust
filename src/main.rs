const MAX: usize = 512;

struct Vectores {
    dimension: usize,
    elemento: [u64; MAX],
}

impl Vectores {
    // Constructor 1: Crea un vector vacío
    fn new() -> Vectores {
        Vectores {
            dimension: 0,
            elemento: [0; MAX],
        }
    }

    // Constructor 2: Crea un vector a partir de un array existente
    fn with_array(vec: Vec<u64>) -> Vectores {
        let mut vector = Vectores::new(); // Reutilizamos el constructor vacío
        
        // Usamos el bucle por referencia para no consumir 'vec' innecesariamente
        for i in &vec { //[1.2.43..5.6]
            vector.add_elemento(*i); // Pasamos el valor desreferenciado
        }

        vector
    }

    fn get_dim(&self) -> usize {
        self.dimension
    }

    fn set_dim(& mut self, dim: usize) {
        self.dimension = dim;
    }

    fn add_elemento(& mut self, elem: u64) {
        if self.dimension < MAX {
            self.elemento[self.dimension] = elem;
            self.dimension += 1;
        }else {
            println!("¡Error! Se alcanzó el tamaño máximo ({})", MAX);
        }
    }

    fn mostrar(&self){
        println!("{:?}", &self.elemento[0..self.dimension]); 
    }

    fn mostrar_datos(&self) {
        for i in 0..self.dimension {
            println!(" Elemento[{}] = {}", i, self.elemento[i]);
        }
    }

    fn insertarle(& mut self, elem: u64, pos: usize) {
        if pos > 0 && pos < self.dimension {
            self.dimension += 1;
            let mut inicial = self.dimension-1;
            while inicial >= pos {
                self.elemento[inicial] = self.elemento[inicial-1];
                inicial -= 1;
            }
            self.elemento[pos-1] = elem; 
        }
    }

    fn reemplazarele(& mut self, e: u64, p: usize) {
        if p > 0 && p <= self.dimension {
            self.elemento[p-1] = e;
        }
    }
  
     fn obtener_pos(&self, e: u64) -> usize {
        //obtine la posicion visual no la real en el vector
        for i in 0..self.dimension {
            if self.elemento[i] == e {
                return i+1;
            }
        }
        return 0;        
    }

    fn obt_pos_real(&self, e: u64) -> usize {
        //devuelve la posicion real (sistema). Si no lo encuentra, que devuelva 600, o que se salga.
        for i in 0..self.dimension {
            if self.elemento[i] == e {
                return i
            }
        }
        return 600;
    }

    fn invertir(& mut self) {
        //invetir el vector.
        let mut izq = 0;
        let mut der = self.dimension-1;

        while izq < der {
            let temp = self.elemento[izq];
            self.elemento[izq] = self.elemento[der];
            self.elemento[der] = temp;

            izq += 1;
            der -= 1;
        }
    }

    fn eliminar(& mut self, e: u64) {
        let pos = self.obt_pos_real(e);
        for i in pos..self.dimension-1 {
            self.elemento[i] = self.elemento[i+1];
        }
        self.dimension -= 1;
    }

    fn eliminar_menor_que(& mut self, e: u64) {
        //Debe eliminar todos los elementos menores al elemento que da el usuario.
        //  3 - 4 - 7 - 0 - 2   usuario, envia el elemento 3
        //  3 - 4 - 7

        let mut i = 0;        
        while i < self.dimension {
            if self.elemento[i] < e {//i = 0. 1
                self.eliminar(self.elemento[i]); // 3 - 4 - 7 
            }else{
                i += 1;
            }
        }
    }

    fn ceros_final(&mut self) {       
        //coloca todos los ceros al final del vector
        let dimencion_inicial = self.dimension;
        self.eliminar_menor_que(1);

        let diferencia = dimencion_inicial - self.dimension;

        for _ in 0..diferencia {
            self.add_elemento(0);
        }
    }

    fn eliminar_repe_dejar_uno(&mut self) {
        //elimina todos los repetidos y deja 1 de los repetidos sirve para varios numeros?
        let mut i = 0;
        while i < self.dimension {
            let num = self.elemento[i];
            let mut repetido = false;
            for j in (i+1)..self.dimension {
                if self.elemento[i] == self.elemento[j] {
                    repetido = true;
                }
            }
            if repetido {
                self.eliminar(num);
            }else{
                i += 1
            }
        }
    }

    fn eliminar_todos_repetidos(&mut self){
        //literal mente borra a todos los repetidos

        let mut no_repetidos = Vec::new();

        // 1. Buscamos qué elementos aparecen exactamente una sola vez
        for i in 0..self.dimension {
            let num = self.elemento[i];
            let mut repetido = false;

            for j in 0..self.dimension {
                // Si encontramos el mismo número en otra posición, está repetido
                if i != j && num == self.elemento[j] {
                    repetido = true;
                    break; // Ya sabemos que está repetido, no hace falta seguir mirando
                }
            }

            // Si nadie lo repitió, lo guardamos temporalmente
            if !repetido {
                no_repetidos.push(num);
            }
        }

        // 2. Actualizamos la nueva dimensión con la cantidad de sobrevivientes
        self.dimension = no_repetidos.len();

        // 3. Volcamos los sobrevivientes al principio de tu arreglo
        for i in 0..self.dimension {
            self.elemento[i] = no_repetidos[i];
        }
    }

    fn burbuja_sort(&mut self) {
        //ordenamiento m a M prueba con el de alado
        // Si el vector tiene 0 o 1 elementos, ya está ordenado
        if self.dimension <= 1 {
            return;
        }

        // 'i' recorre desde el primer elemento hasta el penúltimo
        for i in 0..self.dimension - 1 {
         // 'j' recorre desde el siguiente de 'i' hasta el mismísimo final
            for j in i + 1..self.dimension {
             // Si el de la izquierda es mayor que el de la derecha, los voltea
                if self.elemento[i] > self.elemento[j] {
                    let aux = self.elemento[i];
                    self.elemento[i] = self.elemento[j];
                    self.elemento[j] = aux;
                }
            }
        }
    }

    fn seleccion_sort(& mut self) {
        //ordenamiento busca al minm
        let mut i = 0;
        while i < self.dimension-1 {
            let mut min = i;
            let mut j = i+1;
            while j < self.dimension {
                if self.elemento[j] < self.elemento[min] {
                    min = j;
                }
                j += 1;
            }
            if min != i {
            let aux = self.elemento[i];
            self.elemento[i] = self.elemento[min];
            self.elemento[min] = aux;
            }
            i += 1;
        }        

    }

    fn insercion_sort(& mut self) {
        //ordenamiento
        for i in 1..self.dimension {
            let min = self.elemento[i];
            let mut j = i;
            while j > 0 && self.elemento[j-1] > min {
                self.elemento[j] = self.elemento[j-1];
                j -= 1;
            }
            if j != i {
                self.elemento[j] = min;
            }
        }
    }
    
    //MERGE SORT:
    fn merge_sort(&mut self) {
        if self.dimension <= 1 {
            return;
        }
        self.merge_sort_div(0, self.dimension - 1);
    }

    fn merge_sort_div(&mut self, izq: usize, der: usize) {
        if izq >= der {
            return;  // caso base: un solo elemento
        }

        let mitad = (izq + der) / 2;

        // dividir en dos mitades y ordenar cada una
        self.merge_sort_div(izq, mitad);
        self.merge_sort_div(mitad + 1, der);

        // fusionar las dos mitades ya ordenadas
        self.merge(izq, mitad, der);
    }

    fn merge(&mut self, izq: usize, mitad: usize, der: usize) {
        // 1. Creamos dos vectores temporales para guardar las dos mitades
        // Copiamos la mitad izquierda: desde 'izq' hasta 'mitad'
        let mut mitad_izq = Vec::new();
        for i in izq..=mitad {
            mitad_izq.push(self.elemento[i]);
        }

        // Copiamos la mitad derecha: desde 'mitad + 1' hasta 'der'
        let mut mitad_der = Vec::new();
        for j in (mitad + 1)..=der {
            mitad_der.push(self.elemento[j]);
        }

        // 2. Índices para recorrer los vectores temporales y el arreglo original
        let mut i = 0; // Índice para recorrer mitad_izq
        let mut j = 0; // Índice para recorrer mitad_der
        let mut k = izq; // Índice para colocar los elementos ordenados en el arreglo original

        // 3. Comparamos elemento por elemento de ambas mitades e insertamos el menor
        while i < mitad_izq.len() && j < mitad_der.len() {
            if mitad_izq[i] <= mitad_der[j] {
                self.elemento[k] = mitad_izq[i];
                i += 1;
            } else {
                self.elemento[k] = mitad_der[j];
                j += 1;
            }
            k += 1;
        }

        // 4. Si quedaron elementos sueltos en la mitad izquierda, los copiamos todos
        while i < mitad_izq.len() {
            self.elemento[k] = mitad_izq[i];
            i += 1;
            k += 1;
        }

        // 5. Si quedaron elementos sueltos en la mitad derecha, los copiamos todos
        while j < mitad_der.len() {
            self.elemento[k] = mitad_der[j];
            j += 1;
            k += 1;
        }
    }

    //QICK SORT:
    // 1. El Disparador
    fn quick_sort(&mut self) {
        if self.dimension <= 1 {
            return;
        }
        self.quick_sort_div(0, self.dimension - 1);
    }

    // 2. El Motor Recursivo
    fn quick_sort_div(&mut self, izq: usize, der: usize) {
        if izq >= der {
            return;  // Caso base: subarreglo de 0 o 1 elementos
        }

        let pos_pivote = self.particionar(izq, der);

        // Ordenar la mitad izquierda (solo si el pivote se movió a la derecha de 'izq')
        if pos_pivote > izq {
            self.quick_sort_div(izq, pos_pivote - 1);
        }

        // Ordenar la mitad derecha
        self.quick_sort_div(pos_pivote + 1, der);
    }

    // 3. El Algoritmo de Partición
    fn particionar(&mut self, izq: usize, der: usize) -> usize {
        let pivote = self.elemento[der]; // Corregido a 'elemento' (singular)
        let mut i = izq;                // Mantiene el rastro de la frontera de los menores

        let mut j = izq;
        while j < der {
            if self.elemento[j] <= pivote {
                // Intercambiamos usando el método nativo y seguro de Rust
                self.elemento.swap(i, j);
                i += 1;
            }
            j += 1;
        }

        // Colocar el pivote en su posición final (entre los menores y los mayores)
        self.elemento.swap(i, der);

        i // Retorna la ubicación exacta del pivote
    }

    fn insertar(&mut self, elem: u64, pos: usize){

        let mut dim = self.dimension;

        if self.dimension == MAX{
            return;
        } 

        if pos <= dim {
            //este for empuja todos los elementos a la derecha desde la posicion indicada
            for i in ((pos + 1)..=dim).rev(){
                self.elemento[i] = self.elemento[i - 1];
            }
            self.elemento[pos] = elem;
            self.dimension += 1;
        }
    }

    fn ordenar_pares_e_impares(&mut self){
        //pares a la izquierda y impar a la derecha
        //ideal pasar el vector ordenado
        let mut new_vector = Vectores::new();
        let mut p1 = 0;

        let mut suma = 0;
        for i in 0..self.dimension{
            if self.elemento[i] % 2 == 0 {  
                new_vector.insertar(self.elemento[i], p1);
                p1 += 1;
            } else{
                new_vector.add_elemento(self.elemento[i]);
            }
        }
        *self = new_vector;
    }
}


fn main() {

    let mi_vector_dinamico: Vec<u64> = vec![0, 0, 3, 0, 3, 9, 5, 6, 2, 7, 11];
    //[0, 0, 0, 2, 3, 3, 5, 6, 7, 9, 11]

    let mut v = Vectores::with_array(mi_vector_dinamico);

    // Ahora 'v' es tu estructura con el array estático de siempre.

    v.mostrar();
    v.merge_sort();
    v.mostrar();
    v.ordenar_pares_e_impares();
    //v.insertarle(4, 1);
    v.mostrar();
    //v.quick_sort();
    //v.mostrar();
    /*println!("---------------------------");
    //println!("Inserta elemento 2, en la posicion 2:");
    //v.insertarele(2, 2);
    println!("La posicion del elemento 0 es: {}", v.obtener_pos(0));
    println!("Reemplazar con el numero 9 en la posicion 4");
    v.reemplazarele(9, 4);

    v.mostrar();
    println!("---------------------------");
    println!("La posicion del elemento 9 es: {}", v.obtener_pos(9));

    println!("---------------------------");
    println!("La posicion real del elemento 9 es: {}", v.obt_pos_real(9));


    println!("---------------------------");
    println!("El Vector invertido es: ");
    v.invertir();
    v.mostrar();*/
    println!("---------------------------");
    //v.elim_menor_e(4);
    //v.eliminar(3);
    //println!("La posicion del numero 3 es: {}", v.obt_pos_real(3));
    //v.mostrar();
}
