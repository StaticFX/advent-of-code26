class MyClass
  def solve

    f = File.open('day1/input.txt', 'r').each_line.tally

    solution1 = f.max_by(3) { |_line, count| count }.map { |_line, count| _line.to_i }.reduce(1, :*)
    puts solution1

    solution2 = f.min_by(3) { |_line, count| count }.map { |_line, count| _line.to_i }.reduce(1, :*)
    puts solution2
  end
end

c = MyClass.new
c.solve
