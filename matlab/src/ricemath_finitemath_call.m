function result = ricemath_finitemath_call(name, varargin)
    % RICEMATH_FINITEMATH_CALL Validate real arrays and expand singleton dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:finitemath:invalid_input', 'Inputs must be full real numeric arrays');
        end
        if ~isa(value, 'single')
            varargin{index} = double(value);
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        value = varargin{index};
        dims = max(ndims(shape), ndims(value));
        target = ones(1, dims);
        source = ones(1, dims);
        target(1:ndims(shape)) = size(shape);
        source(1:ndims(value)) = size(value);
        copies = target ./ max(source, 1);
        varargin{index} = repmat(value, copies);
    end
    result = ricemath_finitemath_mex(name, varargin{:});
end
